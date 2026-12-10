import { View } from "nsh";
import { QcLeveyJennings } from "ely/medical";
import { sample } from "../samples/medical";

/** 0892 QcLeveyJennings: a lab quality control chart: each control run against the mean and the one, two and three standard deviation lines, the mean, deviation and spread, and a warning lamp when a run falls outside three. */
export function Demo() {
  return (
    <View class="gap-6">
      <QcLeveyJennings runs={sample.qc_runs} values={sample.qc_values} mean={5.0} sd={0.15} unit="mmol/L" />
      <QcLeveyJennings runs={sample.qc_runs} values={sample.qc_values} mean={5.0} sd={0.3} unit="mmol/L" variant="area" />
    </View>
  );
}
