import { View } from "nsh";
import { ErrorGroupList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1204 ErrorGroupList: errors grouped by cause: a find field, and a card per group with its message, how many events and users it hit, its trend, a key to open it and a key to resolve it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ErrorGroupList titles={sample.error_types} messages={sample.error_messages} counts={sample.error_counts} users={sample.error_users} trends={sample.error_trends} />
      <ErrorGroupList titles={sample.error_types} messages={sample.error_messages} counts={sample.error_counts} users={sample.error_users} trends={sample.error_trends} variant="rail" />
    </View>
  );
}
