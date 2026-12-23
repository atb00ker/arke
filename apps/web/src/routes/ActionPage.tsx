import { Icon } from "@web/components/Icon";
import { PhoneHeader } from "@web/components/Layout";
import { PageTitle } from "@web/components/PageTitle";
import { Toolbar } from "@web/components/Toolbar";
import { isApp, isPhone } from "@web/device";
import path from "@web/routes/path";
import type { FC, FormEvent, ReactNode } from "react";

export type Action = "lock" | "unlock" | "sign" | "check";
export type Content = "text" | "file";

const ACTIONS = {
  lock: { label: "Lock", icon: "lock", text: path.lockText, file: path.lockFile },
  unlock: { label: "Unlock", icon: "unlock", text: path.unlockText, file: path.unlockFile },
  sign: { label: "Sign", icon: "sign", text: path.signText, file: path.signFile },
  check: { label: "Check", icon: "shield", text: path.checkText, file: path.checkFile },
} as const;

const SECTIONS: Record<Action, Action[]> = {
  lock: ["lock", "unlock"],
  unlock: ["lock", "unlock"],
  sign: ["sign", "check"],
  check: ["sign", "check"],
};

type ActionPageProps = {
  action: Action;
  content: Content;
  /** What is worked on, and the result. */
  main: ReactNode;
  /** The settings and the button that starts the work. */
  side: ReactNode;
  onSubmit: () => void;
};

const FILES = isApp ? "Files And Folders" : "File";

function titleOf(action: Action, content: Content): string {
  const { label } = ACTIONS[action];
  if (content === "text") return `${label} Text`;
  return isApp && (action === "lock" || action === "unlock") ? `${label} Files` : `${label} A File`;
}

export const ActionPage: FC<ActionPageProps> = ({ action, content, main, side, onSubmit }) => {
  const signing = action === "sign" || action === "check";
  const title = titleOf(action, content);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    onSubmit();
  };

  return (
    <>
      <PageTitle page={title} />
      {isPhone && <PhoneHeader title={title} />}
      {(!isPhone || signing) && (
        <Toolbar
          action={
            isPhone
              ? undefined
              : SECTIONS[action].map((name) => ({
                  to: ACTIONS[name][content],
                  label: ACTIONS[name].label,
                  icon: ACTIONS[name].icon,
                  active: name === action,
                }))
          }
          content={[
            { to: ACTIONS[action].text, label: "Text", icon: "text", active: content === "text" },
            {
              to: ACTIONS[action].file,
              label: signing ? "File" : FILES,
              icon: "file",
              active: content === "file",
            },
          ]}
        />
      )}
      <main className="mx-auto flex max-w-[1440px] flex-col gap-4 p-4 sm:gap-6 sm:px-8 sm:py-6">
        {signing && <NotHiding />}
        <form
          onSubmit={submit}
          className="grid items-start gap-4 sm:gap-6 lg:grid-cols-[minmax(0,1fr)_386px]"
        >
          <section className="panel">{main}</section>
          <aside className="panel">{side}</aside>
        </form>
      </main>
    </>
  );
};

const NotHiding: FC = () => (
  <div className="flex items-center gap-3.5 rounded-xl border border-notice-line bg-notice-surface px-4.5 py-3.5 text-[15px] text-notice">
    <span className="text-accent">
      <Icon name="sign" size={28} />
    </span>
    <p>
      <b>Signing is not hiding.</b> A signature shows who signed something and that it has not
      changed since. Anyone can still read it. To keep it private, lock it in Protect as well.
    </p>
  </div>
);
