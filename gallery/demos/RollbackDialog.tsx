import { View } from "nsh";
import { RollbackDialog } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1190 RollbackDialog: rolling back a release: a key that opens a dialog with the version live now, the earlier versions to pick from with their dates, a warning, and a hold-to-confirm key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RollbackDialog current="v2.4.0" versions={sample.deploy_versions} dates={sample.deploy_times} />
      <RollbackDialog current="v2.4.0" versions={sample.deploy_versions} dates={sample.deploy_times} variant="destructive" />
    </View>
  );
}
