import { Button } from "@web/components/Button";
import { Component, type ReactNode } from "react";

type State = { failed: boolean };

export class ErrorBoundary extends Component<{ children: ReactNode }, State> {
  override state: State = { failed: false };

  static getDerivedStateFromError(): State {
    return { failed: true };
  }

  override render(): ReactNode {
    if (!this.state.failed) return this.props.children;
    return (
      <main className="mx-auto flex min-h-screen max-w-md flex-col items-center justify-center gap-4 px-4 text-center">
        <h1 className="font-display text-2xl font-semibold">Something Went Wrong</h1>
        <p className="text-muted">
          An unexpected error stopped this page. Your files are as they were.
        </p>
        {/* A full load: moving to another page alone would keep this view open. */}
        <Button variant="main" onClick={() => window.location.assign("/")}>
          Start Again
        </Button>
      </main>
    );
  }
}
