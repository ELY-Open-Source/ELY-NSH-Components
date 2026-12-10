import { View } from "nsh";
import { AlertRuleEditor } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1206 AlertRuleEditor: a rule that raises an alert: its name, the metric, above or below, the threshold, the severity and the channels to notify, saved as one form. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlertRuleEditor metrics={sample.metric_names} channels={sample.alert_channels} />
      <AlertRuleEditor metrics={sample.metric_names} channels={sample.alert_channels} variant="bare" />
    </View>
  );
}
