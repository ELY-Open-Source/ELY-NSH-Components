import { View } from "nsh";
import { IntegrationCard } from "ely/saas";
import { sample } from "../samples/saas";

/** 1126 IntegrationCard: one app to connect: its mark and name, what it does, what it may read and write, a lamp for whether it is connected, and a key to connect or one to disconnect after a confirm. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntegrationCard name={sample.apps[0]} summary={sample.app_summaries[0]} logo="asset:/gallery/assets/panel.png" scopes={sample.app_scopes} connected={true} />
      <IntegrationCard name={sample.apps[1]} summary={sample.app_summaries[1]} logo="" scopes={sample.app_scopes} connected={false} variant="rail" />
    </View>
  );
}
