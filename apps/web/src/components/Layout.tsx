import logo from "@web/assets/logo.svg";
import { Icon, type IconName } from "@web/components/Icon";
import { isPhone } from "@web/device";
import path from "@web/routes/path";
import { useOpenSettings } from "@web/settings/SettingsDialog";
import type { FC, ReactNode } from "react";
import { useRef } from "react";
import { Link, useLocation, useNavigate } from "react-router-dom";

const SIGNING = [path.signText, path.signFile, path.checkText, path.checkFile];

export const Layout: FC<{ children: ReactNode }> = ({ children }) => {
  const { pathname } = useLocation();
  const signing = SIGNING.includes(pathname);

  return (
    <div data-accent={signing ? "sign" : "protect"}>
      {/* On a phone each page has a header of its own. */}
      {!isPhone && <Header signing={signing} helping={pathname === path.help} />}
      {children}
    </div>
  );
};

const Logo: FC = () => (
  <>
    <img src={logo} alt="" width={34} height={34} />
    Arke
  </>
);

const Header: FC<{ signing: boolean; helping: boolean }> = ({ signing, helping }) => (
  <header className="flex flex-wrap items-center gap-x-5 gap-y-3 border-b border-line px-4 py-3.5 sm:px-8">
    <div className="flex flex-1 items-center">
      <Link
        to={path.lockText}
        className="flex items-center gap-3 font-display text-[22px] font-bold"
      >
        <Logo />
      </Link>
    </div>
    <nav
      aria-label="Main"
      className="flex gap-1 rounded-full border border-line bg-surface p-1 max-md:order-last max-md:w-full"
    >
      <SectionLink to={path.lockText} icon="lock" active={!signing && !helping}>
        Protect
      </SectionLink>
      <SectionLink to={path.signText} icon="sign" active={signing}>
        Signature
      </SectionLink>
    </nav>
    <div className="flex flex-1 items-center justify-end gap-3.5 text-sm font-bold">
      <StaysHere>On This Device</StaysHere>
      <Menu />
    </div>
  </header>
);

export const StaysHere: FC<{ children: ReactNode }> = ({ children }) => (
  <span className="flex items-center gap-2 whitespace-nowrap">
    <span className="size-2 rounded-full bg-ok" />
    {children}
  </span>
);

/** The name of the page and the way back. Without a title it is the start of the app. */
export const PhoneHeader: FC<{ title?: string }> = ({ title }) => {
  const navigate = useNavigate();
  return (
    <header className="flex items-center gap-3 px-4 pt-3.5 pb-2">
      {title && (
        <button
          type="button"
          aria-label="Back"
          onClick={() => navigate(-1)}
          className="flex size-11 items-center justify-center rounded-full border border-line"
        >
          <Icon name="back" strokeWidth={2.5} />
        </button>
      )}
      <h1 className="flex min-w-0 flex-1 items-center gap-3 font-display text-[22px] font-bold">
        {title ?? <Logo />}
      </h1>
      <Menu />
    </header>
  );
};

type SectionLinkProps = { to: string; icon: IconName; active: boolean; children: ReactNode };

const SectionLink: FC<SectionLinkProps> = ({ to, icon, active, children }) => (
  <Link
    to={to}
    aria-current={active ? "page" : undefined}
    className={`flex min-h-11 items-center justify-center gap-2.5 rounded-full px-5 max-md:flex-1 ${
      active ? "bg-accent font-extrabold text-on-accent" : "font-bold hover:bg-raised"
    }`}
  >
    <Icon name={icon} />
    {children}
  </Link>
);

const MENU_ITEM = "flex min-h-11 w-full items-center rounded-lg px-3.5 text-left hover:bg-raised";

const Menu: FC = () => {
  const openSettings = useOpenSettings();
  const menu = useRef<HTMLDivElement>(null);
  const close = () => menu.current?.hidePopover();

  return (
    <div className="relative">
      <button
        type="button"
        aria-label="More"
        popoverTarget="menu"
        className="flex size-11 items-center justify-center rounded-full border border-line hover:bg-raised"
      >
        <Icon name="more" strokeWidth={4} />
      </button>
      <div
        ref={menu}
        id="menu"
        popover="auto"
        className="fixed inset-auto top-16 right-4 w-44 rounded-xl border border-line bg-surface p-1.5 text-[15px] font-bold text-fg shadow-xl sm:right-8"
      >
        <button
          type="button"
          className={MENU_ITEM}
          onClick={() => {
            close();
            openSettings("keys");
          }}
        >
          Keys
        </button>
        <button
          type="button"
          className={MENU_ITEM}
          onClick={() => {
            close();
            openSettings("general");
          }}
        >
          Settings
        </button>
        <Link to={path.help} className={MENU_ITEM} onClick={close}>
          Help
        </Link>
      </div>
    </div>
  );
};
