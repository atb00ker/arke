import { Layout } from "@web/components/Layout";
import { isPhone } from "@web/device";
import CheckPage from "@web/routes/CheckPage";
import { DraftProvider } from "@web/routes/drafts";
import HelpPage from "@web/routes/HelpPage";
import HomePage from "@web/routes/HomePage";
import LockPage from "@web/routes/LockPage";
import NotFoundPage from "@web/routes/NotFoundPage";
import path from "@web/routes/path";
import SignPage from "@web/routes/SignPage";
import UnlockPage from "@web/routes/UnlockPage";
import { SettingsProvider } from "@web/settings/SettingsDialog";
import { Route, Routes } from "react-router-dom";

export function AppRouter() {
  return (
    <SettingsProvider>
      <DraftProvider>
        <Layout>
          {/* A key for each page, so that a password typed for one thing is not left in another. */}
          <Routes>
            {isPhone && <Route path={path.home} element={<HomePage />} />}
            <Route path={path.lockText} element={<LockPage key="text" content="text" />} />
            <Route path={path.lockFile} element={<LockPage key="file" content="file" />} />
            <Route path={path.unlockText} element={<UnlockPage key="text" content="text" />} />
            <Route path={path.unlockFile} element={<UnlockPage key="file" content="file" />} />
            <Route path={path.signText} element={<SignPage key="text" content="text" />} />
            <Route path={path.signFile} element={<SignPage key="file" content="file" />} />
            <Route path={path.checkText} element={<CheckPage key="text" content="text" />} />
            <Route path={path.checkFile} element={<CheckPage key="file" content="file" />} />
            <Route path={path.help} element={<HelpPage />} />
            <Route path={path.notFound} element={<NotFoundPage />} />
          </Routes>
        </Layout>
      </DraftProvider>
    </SettingsProvider>
  );
}
