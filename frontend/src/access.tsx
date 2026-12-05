import { useEffect, useRef, useState } from "react";
import {
  type AuthCommand,
  AuthRequestError,
  changeSession,
  loadSession,
  type Session,
} from "./auth-api";
import { AuthForm, type Mode } from "./auth-form";
import { configuration } from "./config";
import { Poker } from "./poker/poker";

type State =
  | { readonly kind: "loading" }
  | { readonly kind: "unavailable" }
  | { readonly kind: "ready"; readonly session: Session };

function failureMessage(command: AuthCommand, error: AuthRequestError): string {
  switch (error.code) {
    case "UNAUTHORIZED":
      return command.type === "register"
        ? "Could not create the account. Check the entries or try a different username."
        : command.type === "login"
          ? "The username or password was not accepted. Check both and try again."
          : "The session changed. Check your session before trying again.";
    case "FORBIDDEN":
      return "This action is unavailable for your current session.";
    case "RATE_LIMITED":
      return "Too many requests. Wait a moment before trying again.";
    case "CSRF_REJECTED":
      return "The session could not be verified. Check your session before trying again.";
    default:
      return "The server did not confirm the action. Check your session before trying again.";
  }
}

export function Access() {
  const [state, setState] = useState<State>({ kind: "loading" });
  const [mode, setMode] = useState<Mode>("login");
  const [message, setMessage] = useState<string>();
  const [busy, setBusy] = useState(false);
  const sending = useRef(false);
  const title = useRef<HTMLHeadingElement>(null);
  const focusNext = useRef(false);

  useEffect(() => {
    if (state.kind !== "loading") return;
    const controller = new AbortController();
    void loadSession(controller.signal).then(
      (session) => {
        if (!controller.signal.aborted) setState({ kind: "ready", session });
      },
      () => {
        if (!controller.signal.aborted) setState({ kind: "unavailable" });
      },
    );
    return () => controller.abort();
  }, [state.kind]);

  useEffect(() => {
    if (!focusNext.current) return;
    focusNext.current = false;
    title.current?.focus();
  });

  async function submit(command: AuthCommand) {
    if (state.kind !== "ready" || sending.current) return;
    sending.current = true;
    setBusy(true);
    setMessage(undefined);
    try {
      const session = await changeSession(state.session, command);
      focusNext.current = true;
      setMode("login");
      setState({ kind: "ready", session });
    } catch (error) {
      if (!(error instanceof AuthRequestError)) throw error;
      setMessage(failureMessage(command, error));
      if (error.code !== "FORBIDDEN" && error.code !== "RATE_LIMITED") {
        if (
          error.code === "UNAUTHORIZED" &&
          (command.type === "login" || command.type === "register")
        ) {
          // The same rejection covers bad credentials and an expired session. Refresh only the session.
          try {
            const session = await loadSession();
            setState({ kind: "ready", session });
          } catch (recoveryError) {
            if (!(recoveryError instanceof AuthRequestError)) throw recoveryError;
            setState({ kind: "unavailable" });
          }
        } else {
          setState({ kind: "unavailable" });
        }
      }
    } finally {
      sending.current = false;
      setBusy(false);
    }
  }

  const identity = state.kind === "ready" ? state.session.identity : undefined;
  if (state.kind === "ready" && (identity?.type === "registered" || identity?.type === "guest")) {
    return (
      <Poker
        key={identity.playerId}
        identity={identity}
        csrfToken={state.session.csrfToken}
        signOut={() =>
          void submit({ type: "logout", protocolVersion: configuration.protocolVersion })
        }
        signingOut={busy}
        sessionError={message}
        headingRef={title}
      />
    );
  }
  const heading =
    state.kind === "ready"
      ? mode === "login"
        ? "Sign in"
        : "Create account"
      : "Access OpenHoldem";

  return (
    <main className="access" data-protocol-version={configuration.protocolVersion}>
      <header className="wordmark">OpenHoldem</header>
      <section className="panel" aria-labelledby="access-title">
        <h1 id="access-title" ref={title} tabIndex={-1}>
          {heading}
        </h1>
        {message && (
          <p className="error" role="alert">
            {message}
          </p>
        )}
        {busy && (
          <p className="hint" role="status">
            Contacting the server…
          </p>
        )}
        {state.kind === "loading" && <p role="status">Checking your session…</p>}
        {state.kind === "unavailable" && (
          <>
            {!message && (
              <p className="error" role="alert">
                Could not load your session. Check your connection and try again.
              </p>
            )}
            <button
              className="primary"
              type="button"
              onClick={() => {
                setMessage(undefined);
                setState({ kind: "loading" });
              }}
            >
              Check session
            </button>
          </>
        )}
        {identity?.type === "bootstrap" && (
          <AuthForm
            mode={mode}
            busy={busy}
            onChangeMode={() => {
              focusNext.current = true;
              setMessage(undefined);
              setMode(mode === "login" ? "register" : "login");
            }}
            onCommand={(command) => void submit(command)}
          />
        )}
      </section>
    </main>
  );
}
