import { View } from "nsh";
import { GeneralSettings } from "ely/saas";
import { sample } from "../samples/saas";

/** 1122 GeneralSettings: a workspace's basics: its name, the address it lives at, its time zone and its language, saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <GeneralSettings name={sample.workspace} slug={sample.workspace_slug} domain="app.example.com" zones={sample.zones} zone={sample.zones[0][0]} languages={sample.languages} />
      <GeneralSettings name={sample.workspace} slug={sample.workspace_slug} domain="app.example.com" zones={sample.zones} zone={sample.zones[1][0]} languages={sample.languages} variant="bare" />
    </View>
  );
}
