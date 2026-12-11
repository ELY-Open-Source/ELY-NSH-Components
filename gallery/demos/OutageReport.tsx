import { View } from "nsh";
import { OutageReport } from "ely/energy";
import { sample } from "../samples/energy";

/** 2387 OutageReport: reporting an outage: what is wrong, the address, what was seen, a box for updates, and a key to send the report. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutageReport address={sample.address} />
      <OutageReport address="" variant="bare" />
    </View>
  );
}
