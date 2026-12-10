import { View } from "nsh";
import { MigrationList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1228 MigrationList: the schema's migrations: how many are pending, keys to run them or roll back the last, and every migration with its version, name, when it ran and its state. */
export function Demo() {
  return (
    <View class="gap-6">
      <MigrationList versions={sample.migration_versions} names={sample.migration_names} applied={sample.migration_applied} />
      <MigrationList versions={sample.migration_versions} names={sample.migration_names} applied={sample.migration_applied} variant="ledger" />
    </View>
  );
}
