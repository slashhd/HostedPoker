import type { LobbyPart, LobbySnapshot, RoomSummary } from "./generated/protocol";
import { ProtocolValidationError, parseServerMessage } from "./protocol";

type Pending = {
  readonly revision: LobbyPart["revision"];
  readonly partCount: number;
  readonly totalRooms: number;
  readonly parts: Map<number, LobbyPart>;
};

function canonical(part: LobbyPart): string {
  const keys = new Set<string>();
  JSON.stringify(part, (key, value: unknown) => {
    keys.add(key);
    return value;
  });
  return JSON.stringify(part, [...keys].sort());
}

export class LobbyAssembler {
  private pending: Pending | undefined;
  private published: LobbySnapshot | undefined;

  get snapshot(): LobbySnapshot | undefined {
    return this.published && structuredClone(this.published);
  }

  reset(): void {
    this.pending = undefined;
    this.published = undefined;
  }

  accept(value: unknown): LobbySnapshot | undefined {
    const message = parseServerMessage(value);
    let part: LobbyPart;
    switch (message.type) {
      case "lobby_snapshot":
      case "lobby_updated":
        part = message.part;
        break;
      case "welcome":
      case "room_snapshot":
      case "room_updated":
      case "command_result":
      case "room_closed":
      case "error":
        throw new ProtocolValidationError("INVALID_MESSAGE");
      default:
        return assertNever(message);
    }
    if (new TextEncoder().encode(JSON.stringify(message)).length > 65_536) {
      throw new ProtocolValidationError("INVALID_MESSAGE");
    }
    const revision = BigInt(part.revision);
    if (this.published && revision < BigInt(this.published.revision)) return undefined;
    if (this.pending && revision < BigInt(this.pending.revision)) return undefined;
    if (
      part.partIndex >= part.partCount ||
      part.rooms.length > part.totalRooms ||
      (part.totalRooms === 0
        ? part.partCount !== 1 || part.rooms.length !== 0
        : part.partCount > part.totalRooms || part.rooms.length === 0)
    ) {
      throw new ProtocolValidationError("INVALID_MESSAGE");
    }
    const pending =
      this.pending?.revision === part.revision
        ? this.pending
        : {
            revision: part.revision,
            partCount: part.partCount,
            totalRooms: part.totalRooms,
            parts: new Map<number, LobbyPart>(),
          };
    if (pending.partCount !== part.partCount || pending.totalRooms !== part.totalRooms) {
      throw new ProtocolValidationError("INVALID_MESSAGE");
    }
    const previous = pending.parts.get(part.partIndex);
    if (previous) {
      if (canonical(previous) !== canonical(part))
        throw new ProtocolValidationError("INVALID_MESSAGE");
      return undefined;
    }
    const parts = new Map(pending.parts);
    parts.set(part.partIndex, structuredClone(part));
    const rooms: RoomSummary[] = [];
    for (const [, item] of [...parts].sort(([left], [right]) => left - right))
      rooms.push(...item.rooms);
    if (
      rooms.length > pending.totalRooms ||
      new Set(rooms.map((room) => room.roomId)).size !== rooms.length ||
      (parts.size === pending.partCount && rooms.length !== pending.totalRooms)
    ) {
      throw new ProtocolValidationError("INVALID_MESSAGE");
    }
    this.pending = { ...pending, parts };
    if (parts.size !== pending.partCount) return undefined;
    if (this.published?.revision === part.revision) return undefined;
    this.published = { revision: part.revision, rooms };
    return this.snapshot;
  }
}

function assertNever(_value: never): never {
  throw new ProtocolValidationError("INVALID_MESSAGE");
}
