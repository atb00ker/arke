import { PhoneHeader } from "@web/components/Layout";
import { PageTitle } from "@web/components/PageTitle";
import { isApp, isPhone } from "@web/device";
import type { FC, ReactNode } from "react";

const HelpPage: FC = () => (
  <>
    {isPhone && <PhoneHeader title="Help" />}
    <main className="mx-auto flex max-w-3xl flex-col gap-4 p-4 sm:gap-6 sm:py-8">
      <PageTitle page="Help" />
      <h1 className="font-display text-3xl font-semibold">How Arke Protects</h1>
      <Topic title="Locking">
        <p>
          Locking makes a message or a file unreadable. Only the right password or key file turns it
          back. Whoever finds it sees how large it is, and nothing else.
        </p>
        <p>
          Your original stays as it is. Unlock the locked copy once before you delete the original.
        </p>
      </Topic>
      <Topic title="Password Or Key File">
        <p>
          <b>A password</b> is good for one message to somebody you can talk to. Tell them the
          password in another way, such as a phone call, never in the same message.
        </p>
        <p>
          <b>A key file</b> is good for people who send you things often. It comes with a{" "}
          <b>lock</b>, like a padlock and its key. Give the lock to everyone: they lock things with
          it, and only your key file opens them.
        </p>
      </Topic>
      <Topic title="If The Password Or Key File Is Lost">
        <p>
          <b>Then the content is lost.</b> There is no reset and no secret way in, because others
          could use it too. So write the password on paper, and copy the key file to a second place.
          You can also make a spare key file and lock important things for both.
        </p>
      </Topic>
      <Topic title="Comparing Digits">
        <p>
          When somebody sends you their lock or the public part of their signing key, call them and
          compare the 30 digits that Arke shows. If they are the same, nobody swapped the key on the
          way.
        </p>
      </Topic>
      <Topic title="Signing Is Something Else">
        <p>
          A signature shows who made something and that nobody changed it. <b>It hides nothing.</b>{" "}
          Everybody can read what you signed.
        </p>
      </Topic>
      <Topic title="What Leaves This Device">
        <p>
          Nothing. Messages, files, passwords and keys are worked on{" "}
          {isApp
            ? "on this device, also without a connection. Arke"
            : "in your browser. Once this page is open, it also works without a connection. The browser"}{" "}
          remembers the names and public parts of your keys, and your settings.
        </p>
      </Topic>
    </main>
  </>
);

const Topic: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <section className="panel gap-3! leading-relaxed">
    <h2 className="panel-title">{title}</h2>
    {children}
  </section>
);

export default HelpPage;
