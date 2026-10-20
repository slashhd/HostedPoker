import fixtures from "./generated/fixtures.json";
import { parseRestRequest } from "./protocol";

const request = fixtures.restRequest
  .map(parseRestRequest)
  .find((item) => item.type === "create_room");
if (request?.type !== "create_room") throw new TypeError("Missing settings fixture");
const settings = request.settings;

export function room(index: number) {
  return {
    roomId: `00000000-0000-0000-0000-${index.toString(16).padStart(12, "0")}`,
    incarnationId: `00000000-0000-0000-0001-${index.toString(16).padStart(12, "0")}`,
    code: "ABCDEFGH",
    name: settings.name,
    occupiedSeats: 1,
    settings,
    locked: false,
    phase: { type: "waiting" },
  };
}

export function event(partIndex = 0, revision = "0") {
  return {
    type: "lobby_snapshot",
    protocolVersion: 1,
    part: { revision, partIndex, partCount: 2, totalRooms: 2, rooms: [room(partIndex)] },
  };
}
