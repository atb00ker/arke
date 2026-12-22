import { EngineError } from "@web/engine";
import { useCallback, useEffect, useRef, useState } from "react";

type State<Result> =
  | { status: "idle" }
  | { status: "busy" }
  | { status: "done"; result: Result }
  | { status: "failed"; error: EngineError };

export type Task<Result> = State<Result> & {
  start: (work: () => Promise<Result>) => Promise<void>;
  /** Forgets the result, because what it was made from changed. */
  reset: () => void;
};

/** One piece of work a person starts with a button. Only the latest answer counts. */
export function useTask<Result>(): Task<Result> {
  const [state, setState] = useState<State<Result>>({ status: "idle" });
  const latest = useRef(0);

  const reset = useCallback(() => {
    latest.current++;
    setState({ status: "idle" });
  }, []);

  const start = useCallback(async (work: () => Promise<Result>) => {
    const current = ++latest.current;
    setState({ status: "busy" });
    let next: State<Result>;
    try {
      next = { status: "done", result: await work() };
    } catch (error) {
      next = { status: "failed", error: toEngineError(error) };
    }
    if (current === latest.current) setState(next);
  }, []);

  return { ...state, start, reset };
}

type Reading<Value> = { value?: Value; error?: EngineError };

/**
 * What the library says about something while a person types or after they choose a file. Empty
 * until the answer is there. `ask` is undefined when there is nothing to ask about.
 */
export function useReading<Value>(
  ask: (() => Promise<Value>) | undefined,
  subject: unknown
): Reading<Value> {
  const [answer, setAnswer] = useState<{ subject: unknown; reading: Reading<Value> }>();
  const latestAsk = useRef(ask);
  latestAsk.current = ask;

  // `subject` stands for the question, which is a new function each time.
  useEffect(() => {
    let stale = false;
    const timer = setTimeout(async () => {
      let reading: Reading<Value> = {};
      try {
        reading = { value: await latestAsk.current?.() };
      } catch (error) {
        reading = { error: toEngineError(error) };
      }
      if (!stale) setAnswer({ subject, reading });
    }, TYPING_PAUSE);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [subject]);

  return ask && answer && answer.subject === subject ? answer.reading : {};
}

const TYPING_PAUSE = 150;

function toEngineError(error: unknown): EngineError {
  return error instanceof EngineError
    ? error
    : new EngineError("Something went wrong. Nothing was changed. Try again.");
}
