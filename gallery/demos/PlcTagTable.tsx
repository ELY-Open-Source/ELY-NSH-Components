import { View } from "nsh";
import { PlcTagTable } from "ely/industry";
import { sample } from "../samples/industry";

/** 2198 PlcTagTable: PLC tags to read and write: a search over them, and each tag's address, value and quality in a table whose values can be written. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlcTagTable rows={sample.plc_rows} />
      <PlcTagTable rows={sample.plc_rows} variant="sheet" />
    </View>
  );
}
