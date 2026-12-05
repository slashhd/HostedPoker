import type { SubmitEvent } from "react";
import type { AuthCommand } from "./auth-api";
import { configuration } from "./config";

export type Mode = "login" | "register";

type Props = {
  readonly mode: Mode;
  readonly busy: boolean;
  readonly onChangeMode: () => void;
  readonly onCommand: (command: AuthCommand) => void;
};

export function AuthForm({ mode, busy, onChangeMode, onCommand }: Props) {
  const registering = mode === "register";
  const protocolVersion = configuration.protocolVersion;

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const data = new FormData(event.currentTarget);
    const username = data.get("username");
    const password = data.get("password");
    if (typeof username !== "string" || typeof password !== "string") return;
    const displayName = data.get("displayName");
    if (registering) {
      if (typeof displayName !== "string") return;
      onCommand({ type: "register", protocolVersion, username, displayName, password });
    } else {
      onCommand({ type: "login", protocolVersion, username, password });
    }
  }

  return (
    <>
      <form key={mode} onSubmit={submit} aria-busy={busy} aria-labelledby="access-title">
        <label htmlFor="username">Username</label>
        <input
          id="username"
          name="username"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          required
          pattern="[A-Za-z0-9_]{3,24}"
          aria-describedby={registering ? "username-hint" : undefined}
          readOnly={busy}
        />
        {registering && (
          <>
            <p id="username-hint" className="hint">
              3–24 letters, digits or underscores.
            </p>
            <label htmlFor="display-name">Display name</label>
            <input
              id="display-name"
              name="displayName"
              autoComplete="nickname"
              required
              readOnly={busy}
            />
          </>
        )}
        <label htmlFor="password">Password</label>
        <input
          id="password"
          name="password"
          type="password"
          autoComplete={registering ? "new-password" : "current-password"}
          required
          minLength={12}
          aria-describedby={registering ? "password-hint" : undefined}
          readOnly={busy}
        />
        {registering && (
          <p id="password-hint" className="hint">
            Use 12–128 characters.
          </p>
        )}
        <button className="primary" disabled={busy} type="submit">
          {registering ? "Create account" : "Sign in"}
        </button>
      </form>
      <div className="alternatives">
        <button type="button" disabled={busy} onClick={onChangeMode}>
          {registering ? "Back to sign in" : "Create an account"}
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => onCommand({ type: "guest", protocolVersion })}
        >
          Continue as guest
        </button>
        <p className="hint">Guest sessions do not save statistics.</p>
      </div>
    </>
  );
}
