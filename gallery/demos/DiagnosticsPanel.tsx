import { View } from "nsh";
import { DiagnosticsPanel } from "ely/home";
import { sample } from "../samples/home";

/** 1612 DiagnosticsPanel: a device's diagnostics: keys to ping it or export a report, and the last report as folding JSON. */
export function Demo() {
  return (
    <View class="gap-6">
      <DiagnosticsPanel report={sample.diagnostics} />
      <DiagnosticsPanel report={sample.diagnostics} variant="text" />
    </View>
  );
}
