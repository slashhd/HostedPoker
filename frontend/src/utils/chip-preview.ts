import {
  type PreviewInput,
  type PreviewResult,
  parsePreviewReply,
  parsePreviewRequest,
  type WireRequest,
} from "./chip-preview-protocol";
import { assertNever, ChipError, parseMoney } from "./money";

type Job = {
  readonly request: WireRequest;
  readonly resolve: (result: PreviewResult) => void;
  readonly reject: (error: ChipError) => void;
  superseded: boolean;
};

export class ChipPreview {
  private static shared: ChipPreview | null = null;
  private readonly worker = new Worker(new URL("./chip-preview.worker.ts", import.meta.url), {
    type: "module",
  });
  private sequence = 0;
  private active: Job | null = null;
  private queued: Job | null = null;
  private closed = false;
  private constructor() {
    this.worker.addEventListener("message", this.receive);
    this.worker.addEventListener("error", this.failed);
    this.worker.addEventListener("messageerror", this.failed);
  }
  static open(): ChipPreview {
    if (ChipPreview.shared === null) ChipPreview.shared = new ChipPreview();
    return ChipPreview.shared;
  }
  get status() {
    return {
      inFlight: this.active === null ? 0 : 1,
      queued: this.queued === null ? 0 : 1,
      closed: this.closed,
    };
  }
  preview(input: PreviewInput): Promise<PreviewResult> {
    if (this.closed) return Promise.reject(new ChipError("Closed"));
    if (this.sequence === Number.MAX_SAFE_INTEGER) {
      this.dispose();
      return Promise.reject(new ChipError("Closed"));
    }
    const request = structuredClone({ ...input, id: ++this.sequence });
    try {
      parsePreviewRequest(request);
    } catch (error) {
      if (error instanceof ChipError) return Promise.reject(error);
      throw error;
    }
    this.cancel();
    return new Promise((resolve, reject) => {
      const job: Job = { request, resolve, reject, superseded: false };
      if (this.active === null) this.send(job);
      else this.queued = job;
    });
  }
  cancel(): void {
    if (this.active !== null) {
      this.active.superseded = true;
      this.active.reject(new ChipError("Superseded"));
    }
    this.queued?.reject(new ChipError("Superseded"));
    this.queued = null;
  }
  dispose(): void {
    if (this.closed) return;
    this.closed = true;
    this.worker.removeEventListener("message", this.receive);
    this.worker.removeEventListener("error", this.failed);
    this.worker.removeEventListener("messageerror", this.failed);
    this.worker.terminate();
    ChipPreview.shared = null;
    this.active?.reject(new ChipError("Closed"));
    this.queued?.reject(new ChipError("Closed"));
    this.active = null;
    this.queued = null;
  }
  private send(job: Job): void {
    this.active = job;
    this.worker.postMessage(job.request);
  }
  private readonly receive = (event: MessageEvent<unknown>): void => {
    try {
      const reply = parsePreviewReply(event.data);
      const job = this.active;
      if (job === null || reply.id !== job.request.id) return;
      if (!job.superseded) {
        switch (reply.type) {
          case "error":
            job.reject(new ChipError(reply.code));
            break;
          case "preview":
            job.resolve({
              counts: reply.counts,
              value: parseMoney(reply.value),
              stats: reply.stats,
            });
            break;
          default:
            assertNever(reply);
        }
      }
      this.active = null;
      const next = this.queued;
      this.queued = null;
      if (next !== null) this.send(next);
    } catch (error) {
      if (error instanceof ChipError) {
        this.failed();
        return;
      }
      throw error;
    }
  };
  private readonly failed = (): void => {
    this.active?.reject(new ChipError("WorkerFailure"));
    this.queued?.reject(new ChipError("WorkerFailure"));
    this.dispose();
  };
}
