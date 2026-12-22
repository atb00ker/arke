import "@web/assets/styles/main.css";
import { ErrorBoundary } from "@web/components/ErrorBoundary";
import { loadLibrary } from "@web/engine";
import { AppRouter } from "@web/routes";
import { applyTheme, preferences } from "@web/settings/preferences";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BrowserRouter } from "react-router-dom";

applyTheme(preferences.get().theme);
// Started early. A failure is shown when the library is first used, which tries again.
loadLibrary().catch(() => {});

const container = document.getElementById("root");
if (container) {
  createRoot(container).render(
    <StrictMode>
      <BrowserRouter>
        <ErrorBoundary>
          <AppRouter />
        </ErrorBoundary>
      </BrowserRouter>
    </StrictMode>
  );
}
