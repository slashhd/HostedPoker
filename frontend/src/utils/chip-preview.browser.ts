import { ChipPreview } from "./chip-preview";
import { type PreviewInput, parsePreviewReply, type WireReply } from "./chip-preview-protocol";
import { ChipError } from "./money";

const input = {
  type: "change",
  cap: "1000000",
  amount: "6",
  solver: { type: "custom", values: ["1", "3", "4"] },
} as const;
async function failure(promise: Promise<unknown>): Promise<string> {
  try {
    await promise;
    return "unexpected_success";
  } catch (error) {
    if (error instanceof ChipError) return error.code;
    throw error;
  }
}
export async function runPreviewQA() {
  const client = ChipPreview.open();
  const shared = client === ChipPreview.open();
  try {
    const first = await client.preview(input);
    const maximum = await client.preview({ ...input, amount: "1000000" });
    const repeated = await client.preview({ ...input, amount: "11" });
    const physical = await client.preview({
      type: "physical",
      cap: input.cap,
      solver: input.solver,
      counts: [0, 0, 3],
      payment: { type: "manual", debit: "2", counts: [0, 0, 2] },
    });
    const numeric = await client.preview({
      type: "numeric",
      cap: input.cap,
      stack: "12",
      payment: { type: "automatic", debit: "2" },
    });
    const overCap = await failure(client.preview({ ...input, cap: "1000001" }));
    const burst = Array.from({ length: 100 }, () =>
      client
        .preview({
          ...input,
          amount: "11",
          solver: { type: "custom", values: ["1", "2", "5", "7"] },
        })
        .then(
          (result) => ({ type: "resolved", counts: result.counts, value: result.value.toString() }),
          (error) => {
            if (error instanceof ChipError) return { type: "rejected", code: error.code };
            throw error;
          },
        ),
    );
    const bounded = client.status;
    const outcomes = await Promise.all(burst);
    let published = 0;
    const cancelled = failure(
      client
        .preview({ ...input, solver: { type: "custom", values: ["1", "11"] } })
        .then((result) => {
          published++;
          return result;
        }),
    );
    client.cancel();
    const afterCancel = await client.preview(input);
    const cancelledCode = await cancelled;
    const blocker = failure(
      client.preview({ ...input, solver: { type: "custom", values: ["1", "13"] } }),
    );
    const mutable = {
      ...input,
      amount: "6",
      solver: { type: "custom" as const, values: ["1", "3", "4"] },
    };
    const snapshotPromise = client.preview(mutable);
    mutable.amount = "11";
    mutable.solver.values[1] = "2";
    const snapshot = await snapshotPromise;
    await blocker;
    let cache = afterCancel.stats;
    for (let coin = 2; coin <= 10; coin++) {
      const request: PreviewInput = {
        ...input,
        solver: { type: "custom", values: ["1", String(coin)] },
      };
      cache = (await client.preview(request)).stats;
    }
    const terminated = failure(client.preview(input));
    client.dispose();
    return {
      shared,
      first: { counts: first.counts, value: first.value.toString() },
      maximum: maximum.counts,
      repeated: repeated.stats,
      physical: { counts: physical.counts, value: physical.value.toString() },
      numeric: { counts: numeric.counts, value: numeric.value.toString() },
      overCap,
      bounded,
      outcomes,
      cancelledCode,
      snapshot: { counts: snapshot.counts, value: snapshot.value.toString() },
      published,
      cache,
      terminated: await terminated,
      status: client.status,
      afterClose: await failure(client.preview(input)),
    };
  } finally {
    client.dispose();
  }
}

export async function runRawWorkerQA() {
  const worker = new Worker(new URL("./chip-preview.worker.ts", import.meta.url), {
    type: "module",
  });
  const send = (payload: unknown): Promise<WireReply> =>
    new Promise((resolve, reject) => {
      worker.addEventListener(
        "message",
        (event: MessageEvent<unknown>) => {
          try {
            resolve(parsePreviewReply(event.data));
          } catch (error) {
            if (error instanceof ChipError) {
              reject(error);
              return;
            }
            throw error;
          }
        },
        { once: true },
      );
      worker.postMessage(payload);
    });
  try {
    const cap = await send({ ...input, id: 1, cap: "1000001" });
    const malformed = await send({ ...input, id: 2, amount: 6 });
    const unknown = await send({ ...input, id: 3, authority: true });
    const valid = await send({ ...input, id: 4 });
    return { cap, malformed, unknown, valid };
  } finally {
    worker.terminate();
  }
}
