import { View } from "nsh";
import { ChannelHeader } from "ely/social";
import { sample } from "../samples/social";

/** 1904 ChannelHeader: the top of a channel: its hash name, the topic folded to one line beside a rule, the member count, and threads, pins, members and search keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelHeader name={sample.channels[0]} topic={sample.channel_topic} members={1240} />
      <ChannelHeader name={sample.channels[3]} topic={sample.channel_topic} members={38} variant="keys" />
    </View>
  );
}
