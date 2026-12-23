import { isPhone } from "@web/device";

const path = {
  home: "/",
  // The phone app starts with a page of its own, everything else with a text to lock.
  lockText: isPhone ? "/lock/text" : "/",
  lockFile: "/lock/file",
  unlockText: "/unlock/text",
  unlockFile: "/unlock/file",
  signText: "/sign/text",
  signFile: "/sign/file",
  checkText: "/check/text",
  checkFile: "/check/file",
  help: "/help",
  notFound: "*",
};

export default path;
