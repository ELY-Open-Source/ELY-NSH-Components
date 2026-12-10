import { View } from "nsh";
import { SqlEditor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1224 SqlEditor: writing SQL: the connection in use, a menu of recent queries, a run key, the query in an editor, and a status strip with the connection and line count. */
export function Demo() {
  return (
    <View class="gap-6">
      <SqlEditor value={sample.sql} connection={sample.db_name} history={sample.sql_history} />
      <SqlEditor value={sample.sql} connection={sample.db_name} history={sample.sql_history} variant="bare" />
    </View>
  );
}
