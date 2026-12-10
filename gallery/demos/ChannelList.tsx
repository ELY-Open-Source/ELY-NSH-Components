import { View } from "nsh";
import { ChannelList } from "ely/social";
import { sample } from "../samples/social";

/** 1903 ChannelList: a server's channels in folding categories down the side, the open one marked, the unread count at the foot and a key to make a channel. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelList categories={sample.channel_groups} channels={sample.channels} members={[0, 0, 0, 1, 1]} current={0} unread={12} />
      <ChannelList categories={sample.channel_groups} channels={sample.channels} members={[0, 0, 0, 1, 1]} current={3} unread={0} variant="ink" />
    </View>
  );
}
