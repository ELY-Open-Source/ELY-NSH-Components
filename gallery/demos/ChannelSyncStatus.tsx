import { View } from "nsh";
import { ChannelSyncStatus } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0699 ChannelSyncStatus: each sales channel with a lamp for its sync state, when it last synced, and a key to sync it now; a failed one names its error. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChannelSyncStatus channels={sample.channels} states={[0, 1, 2]} times={[Date.now() - 4 * 60e3, Date.now() - 30e3, Date.now() - 3 * 3600e3]} errors={sample.channel_errors} />
      <ChannelSyncStatus channels={sample.channels} states={[0, 1, 2]} times={[Date.now() - 4 * 60e3, Date.now() - 30e3, Date.now() - 3 * 3600e3]} errors={sample.channel_errors} variant="stamp" />
    </View>
  );
}
