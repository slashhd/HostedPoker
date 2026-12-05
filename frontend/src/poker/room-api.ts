import { configuration } from "../config";
import type { RestResponse, RoomAccessUpdate, RoomSettings } from "../types/generated/protocol";
import { parseRestRequest, parseRestResponse } from "../types/protocol";

export type JoinedRoom = Extract<RestResponse, { type: "joined_room" }>;
export type RoomKey = Pick<JoinedRoom, "roomId" | "incarnationId">;

export class RoomRequestError extends Error {
  readonly name = "RoomRequestError";
}

async function roomRequest(path: string, init?: RequestInit): Promise<RestResponse> {
  try {
    const timeout = AbortSignal.timeout(10_000);
    const response = await fetch(`${configuration.apiBasePath}/rooms${path}`, {
      ...init,
      credentials: "same-origin",
      cache: "no-store",
      redirect: "error",
      signal: init?.signal ? AbortSignal.any([init.signal, timeout]) : timeout,
    });
    const body: unknown = await response.json();
    const result = parseRestResponse(body);
    if (response.ok && result.type !== "error") return result;
    switch (result.type === "error" ? result.error.type : undefined) {
      case "ROOM_FULL":
        throw new RoomRequestError("This table is full.");
      case "INVALID_PASSWORD":
        throw new RoomRequestError("Enter the table's password and try again.");
      case "ROOM_UNAVAILABLE":
        throw new RoomRequestError("Table not found. Check the code or refresh the list.");
      case "UNAUTHORIZED":
      case "CSRF_REJECTED":
        throw new RoomRequestError("Your session changed. Reload the page to check it.");
      case "FORBIDDEN":
        throw new RoomRequestError("If you are seated at another table, leave it first.");
      case "RATE_LIMITED":
        throw new RoomRequestError("Too many requests. Wait a moment and try again.");
      case "INVALID_SETTINGS":
        throw new RoomRequestError(
          "The table settings were not accepted. Check the blinds and buy-ins.",
        );
      default:
        throw new RoomRequestError(
          "The server did not confirm the request. Refresh the list before trying again.",
        );
    }
  } catch (error) {
    if (error instanceof RoomRequestError) throw error;
    throw new RoomRequestError(
      "Could not reach the table service. Check your connection and try again.",
    );
  }
}

export async function listRooms(signal?: AbortSignal) {
  const response = await roomRequest("", signal ? { signal } : undefined);
  if (response.type !== "rooms") throw new RoomRequestError("Could not load the tables.");
  return response.snapshot.rooms;
}

type Admission =
  | { readonly mode: "create"; readonly settings: RoomSettings; readonly access: RoomAccessUpdate }
  | {
      readonly mode: "join";
      readonly code: string;
      readonly password: string | null;
    };

export async function enterRoom(csrfToken: string, admission: Admission): Promise<JoinedRoom> {
  const protocolVersion = configuration.protocolVersion;
  const commandId = crypto.randomUUID();
  const request = parseRestRequest(
    admission.mode === "create"
      ? {
          type: "create_room",
          protocolVersion,
          commandId,
          password:
            admission.access.password.type === "set" ? admission.access.password.value : null,
          hidden: admission.access.hidden,
          settings: admission.settings,
        }
      : {
          type: "join_by_code",
          protocolVersion,
          commandId,
          code: admission.code,
          password: admission.password,
          buyIn: null,
        },
  );
  const response = await roomRequest(admission.mode === "create" ? "" : "/join-by-code", {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-CSRF-Token": csrfToken },
    body: JSON.stringify(request),
  });
  if (response.type !== "joined_room")
    throw new RoomRequestError("The server did not confirm your seat.");
  return response;
}
