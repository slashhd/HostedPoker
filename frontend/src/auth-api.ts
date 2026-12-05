import { configuration } from "./config";
import type { ProtocolError, RestRequest, RestResponse } from "./types/generated/protocol";
import { parseRestResponse } from "./types/protocol";

export type Session = Extract<RestResponse, { type: "session" }>;
export type AuthCommand = Extract<RestRequest, { type: "register" | "login" | "guest" | "logout" }>;

export class AuthRequestError extends Error {
  readonly name = "AuthRequestError";

  constructor(readonly code: ProtocolError["type"] | "UNAVAILABLE") {
    super(code);
  }
}

async function requestSession(path: string, init?: RequestInit): Promise<Session> {
  try {
    const response = await fetch(`${configuration.apiBasePath}${path}`, {
      ...init,
      cache: "no-store",
      credentials: "same-origin",
      redirect: "error",
      signal: init?.signal
        ? AbortSignal.any([init.signal, AbortSignal.timeout(20_000)])
        : AbortSignal.timeout(20_000),
    });
    const body: unknown = await response.json();
    const result = parseRestResponse(body);
    if (!response.ok && result.type === "error") throw new AuthRequestError(result.error.type);
    if (response.ok && result.type === "session") return result;
    throw new AuthRequestError("UNAVAILABLE");
  } catch (error) {
    if (error instanceof AuthRequestError) throw error;
    throw new AuthRequestError("UNAVAILABLE");
  }
}

export function loadSession(signal?: AbortSignal): Promise<Session> {
  return requestSession("/session", signal ? { signal } : undefined);
}

export function changeSession(session: Session, command: AuthCommand): Promise<Session> {
  return requestSession(`/auth/${command.type}`, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-CSRF-Token": session.csrfToken },
    body: JSON.stringify(command),
  });
}
