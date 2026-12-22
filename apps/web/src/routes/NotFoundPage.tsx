import { PageTitle } from "@web/components/PageTitle";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const NotFoundPage: FC = () => (
  <main className="flex flex-col items-center gap-4 px-4 py-24 text-center">
    <PageTitle page="Page Not Found" />
    <h1 className="font-display text-2xl font-semibold">Page Not Found</h1>
    <Link to={path.lockText} className="font-bold text-accent underline">
      Lock Something Instead
    </Link>
  </main>
);

export default NotFoundPage;
