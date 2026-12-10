import { View } from "nsh";
import { DataSeeder } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1234 DataSeeder: filling a table with test data: the table, how many rows, which columns to fill, a progress bar while it runs, and a key to start. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataSeeder tables={sample.db_tables} columns={sample.seed_columns} progress={0} />
      <DataSeeder tables={sample.db_tables} columns={sample.seed_columns} progress={42} variant="bare" />
    </View>
  );
}
