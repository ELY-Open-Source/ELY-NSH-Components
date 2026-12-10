import { View } from "nsh";
import { ServerSidebar } from "ely/social";
import { sample } from "../samples/social";

/** 1915 ServerSidebar: the rail of servers down the far edge: home on top, each server's mark with its unread lamp, the one open marked, and an add key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServerSidebar servers={sample.servers} unread={[1, 3]} current={0} />
      <ServerSidebar servers={sample.servers} unread={[2]} current={1} variant="expanded" />
    </View>
  );
}
