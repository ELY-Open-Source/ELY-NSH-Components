import { View } from "nsh";
import { LiveBrowserView } from "ely/ai";
import { sample } from "../samples/ai";

/** 2556 LiveBrowserView: the agent's browser live: the address it is on, the page as it streams with what the agent is doing, and keys to take over or stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveBrowserView url={sample.browser_url} src={sample.browser_src} action={sample.browser_action} />
      <LiveBrowserView url={sample.browser_url} src={sample.browser_src} action={sample.browser_action_2} variant="bare" />
    </View>
  );
}
