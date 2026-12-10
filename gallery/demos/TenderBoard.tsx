import { View } from "nsh";
import { TenderBoard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0769 TenderBoard: loads tendered to carriers in a table; the picked tender's time to answer counting down, accepted or declined from a key pair. */
export function Demo() {
  return (
    <View class="gap-6">
      <TenderBoard rows={sample.tenders} deadlines={[Date.now() + 40 * 60e3, Date.now() + 3 * 3600e3, Date.now() + 26 * 3600e3]} />
      <TenderBoard rows={sample.tenders} deadlines={[Date.now() + 40 * 60e3, Date.now() + 3 * 3600e3, Date.now() + 26 * 3600e3]} variant="inline" />
    </View>
  );
}
