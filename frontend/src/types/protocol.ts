import Ajv, { type ValidateFunction } from "ajv";
import clientSchema from "./generated/client.schema.json";
import type {
  ChipSelection,
  ClientMessage,
  ProtocolError,
  RestRequest,
  RestResponse,
  RoomSettings,
  ServerMessage,
} from "./generated/protocol";
import restRequestSchema from "./generated/rest-request.schema.json";
import restResponseSchema from "./generated/rest-response.schema.json";
import serverSchema from "./generated/server.schema.json";

type ValidationCode = Extract<ProtocolError["type"], "INVALID_MESSAGE" | "PROTOCOL_MISMATCH">;

export class ProtocolValidationError extends Error {
  readonly name = "ProtocolValidationError";

  constructor(readonly code: ValidationCode) {
    super(code);
  }
}

const ajv = new Ajv({ strict: true, allErrors: false, ownProperties: true });
ajv.addFormat("uint32", {
  type: "number",
  validate: (value: number) => Number.isInteger(value) && value >= 0 && value <= 4294967295,
});

const clientValidator = ajv.compile<ClientMessage>(clientSchema);
const serverValidator = ajv.compile<ServerMessage>(serverSchema);
const requestValidator = ajv.compile<RestRequest>(restRequestSchema);
const responseValidator = ajv.compile<RestResponse>(restResponseSchema);
const selectionValidator = ajv.compile<ChipSelection>({
  definitions: clientSchema.definitions,
  $ref: "#/definitions/ChipSelection",
});
const settingsValidator = ajv.compile<RoomSettings>({
  definitions: restRequestSchema.definitions,
  $ref: "#/definitions/RoomSettings",
});

function parse<T>(value: unknown, validate: ValidateFunction<T>): T {
  if (
    typeof value === "object" &&
    value !== null &&
    "protocolVersion" in value &&
    typeof value.protocolVersion === "number" &&
    Number.isInteger(value.protocolVersion) &&
    value.protocolVersion >= 0 &&
    value.protocolVersion <= 4294967295 &&
    value.protocolVersion !== 1
  ) {
    throw new ProtocolValidationError("PROTOCOL_MISMATCH");
  }
  if (validate(value)) return value;
  throw new ProtocolValidationError("INVALID_MESSAGE");
}

export function parseClientMessage(value: unknown): ClientMessage {
  return parse(value, clientValidator);
}

export function parseServerMessage(value: unknown): ServerMessage {
  return parse(value, serverValidator);
}

export function parseRestRequest(value: unknown): RestRequest {
  return parse(value, requestValidator);
}

export function parseRestResponse(value: unknown): RestResponse {
  return parse(value, responseValidator);
}

export function parseRoomSettings(value: unknown): RoomSettings {
  return parse(value, settingsValidator);
}

export function parseChipSelection(value: unknown): ChipSelection {
  return parse(value, selectionValidator);
}
