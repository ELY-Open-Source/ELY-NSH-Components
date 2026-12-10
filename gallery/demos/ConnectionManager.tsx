import { View } from "nsh";
import { ConnectionManager } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1231 ConnectionManager: saved database connections: each with its lamp, host and a connect key, then fields for a new one with a key that tests and saves it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConnectionManager names={sample.db_connections} hosts={sample.db_hosts} states={sample.db_states} />
      <ConnectionManager names={sample.db_connections} hosts={sample.db_hosts} states={sample.db_states} loading={true} variant="inset" />
    </View>
  );
}
