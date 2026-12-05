import { ChangeTable, checkCap, SolverCache } from "./change";
import { type PreviewRequest, parsePreviewRequest, type WireReply } from "./chip-preview-protocol";
import { Inventory, payNumeric } from "./chips";
import { assertNever, ChipError, formatMoney } from "./money";

export class PreviewEngine {
  private readonly cache = new SolverCache();
  get stats() {
    return this.cache.stats;
  }
  evaluate(payload: unknown): WireReply {
    let id = 0;
    if (
      typeof payload === "object" &&
      payload !== null &&
      "id" in payload &&
      typeof payload.id === "number" &&
      Number.isSafeInteger(payload.id) &&
      payload.id > 0
    )
      id = payload.id;
    try {
      const request = parsePreviewRequest(payload);
      switch (request.type) {
        case "numeric":
          return {
            type: "preview",
            id: request.id,
            counts: null,
            value: formatMoney(payNumeric(request.stack, request.payment, request.cap)),
            stats: this.cache.stats,
          };
        case "change":
          checkCap(request.amount, request.cap);
          return this.withSolver(request, (table) => ({
            type: "preview",
            id: request.id,
            counts: table.counts(request.amount),
            value: formatMoney(request.amount),
            stats: this.cache.stats,
          }));
        case "physical": {
          const owned = Inventory.create(request.solver.denominations, request.counts, request.cap);
          const result = owned.pay(request.payment, {
            denominations: request.solver.denominations,
            cap: request.cap,
            counts: (amount) => this.withSolver(request, (table) => table.counts(amount)),
          });
          return {
            type: "preview",
            id: request.id,
            counts: result.counts,
            value: formatMoney(result.value),
            stats: this.cache.stats,
          };
        }
        default:
          return assertNever(request);
      }
    } catch (error) {
      if (error instanceof ChipError) return { type: "error", id, code: error.code };
      throw error;
    }
  }
  private withSolver<T>(
    request: Extract<PreviewRequest, { readonly solver: unknown }>,
    consume: (table: ChangeTable) => T,
  ): T {
    const solver = request.solver;
    switch (solver.type) {
      case "automatic":
        return consume(ChangeTable.automatic(solver.target, request.cap));
      case "custom":
        return this.cache.withTable(solver.denominations, request.cap, consume);
      default:
        return assertNever(solver);
    }
  }
}
