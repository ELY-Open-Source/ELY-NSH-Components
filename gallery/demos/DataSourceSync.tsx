import { View } from "nsh";
import { DataSourceSync } from "ely/ai";
import { sample } from "../samples/ai";

/** 2581 DataSourceSync: keeping sources in sync: how often they sync, then each source with its state, when it last synced, and a key to sync it now. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataSourceSync sources={sample.sync_sources} last={sample.sync_last} states={[0, 1, 0, 2]} schedule={1} />
      <DataSourceSync sources={sample.sync_sources} last={sample.sync_last} states={[0, 0, 0, 2]} schedule={0} variant="primary" />
    </View>
  );
}
