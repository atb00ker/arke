import { Icon, type IconName } from "@web/components/Icon";
import { PhoneHeader, StaysHere } from "@web/components/Layout";
import { PageTitle } from "@web/components/PageTitle";
import path from "@web/routes/path";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

/** The start of the phone app, where the actions do not fit into a header. */
const HomePage: FC = () => (
  <>
    <PageTitle page="Home" />
    <PhoneHeader />
    <main className="flex flex-col gap-6 px-4 pb-6">
      <p className="text-[15px] font-bold">
        <StaysHere>Everything Stays On This Phone</StaysHere>
      </p>
      <Group title="Text">
        <Tile to={path.lockText} icon="lock" title="Lock Text" hint="A note or message" main />
        <Tile to={path.unlockText} icon="unlock" title="Unlock Text" hint="Paste locked text" />
      </Group>
      <Group title="Files And Folders">
        <Tile
          to={path.lockFile}
          icon="lock"
          title="Lock Files"
          hint="Photos, papers, anything"
          main
        />
        <Tile to={path.unlockFile} icon="unlock" title="Unlock Files" hint="From an .age file" />
      </Group>
      <div data-accent="sign">
        <Group title="Signature">
          <Tile to={path.signText} icon="sign" title="Sign" hint="Show that it is from you" main />
          <Tile to={path.checkText} icon="shield" title="Check" hint="See who signed it" />
        </Group>
      </div>
    </main>
  </>
);

const Group: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <section>
    <h2 className="panel-title mb-3">{title}</h2>
    <div className="grid grid-cols-2 gap-3">{children}</div>
  </section>
);

type TileProps = { to: string; icon: IconName; title: string; hint: string; main?: boolean };

const Tile: FC<TileProps> = ({ to, icon, title, hint, main = false }) => (
  <Link
    to={to}
    className={`flex flex-col gap-1 rounded-[14px] border p-4 ${
      main ? "border-accent bg-accent text-on-accent" : "border-line bg-surface"
    }`}
  >
    <Icon name={icon} size={26} />
    <span className="mt-1.5 font-display text-[17px] font-semibold">{title}</span>
    <span className={`text-sm ${main ? "" : "text-muted"}`}>{hint}</span>
  </Link>
);

export default HomePage;
