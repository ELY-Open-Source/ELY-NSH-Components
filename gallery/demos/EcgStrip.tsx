import { View } from "nsh";
import { EcgStrip } from "ely/medical";
import { sample } from "../samples/medical";

/** 0887 EcgStrip: an ECG on a scope: the trace sweeping at the heart rate, the rate large on segments, the PR, QRS and QT intervals, and the lead picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <EcgStrip beat={sample.ecg_beat} rate={72} intervals={sample.ecg_intervals} leads={sample.leads} />
      <EcgStrip beat={sample.ecg_beat} rate={118} intervals={sample.ecg_intervals} leads={sample.leads} variant="outline" size="small" />
    </View>
  );
}
