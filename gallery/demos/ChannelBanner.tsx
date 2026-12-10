import { View } from "nsh";
import { ChannelBanner } from "ely/media";
import { sample } from "../samples/media";

/** 1978 ChannelBanner: a channel's top: the wide banner, the avatar, the name with handle and subscribers, the subscribe key, and the channel's tabs. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelBanner banner={sample.banner} name={sample.channels[0]} handle={sample.handles[0]} subscribers="1.2M" />
      <ChannelBanner banner={sample.banner} name={sample.channels[1]} handle={sample.handles[1]} subscribers="48K" variant="frame" />
    </View>
  );
}
