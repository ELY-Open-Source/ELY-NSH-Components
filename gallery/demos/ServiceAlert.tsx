import { View } from "nsh";
import { ServiceAlert } from "ely/travel";
import { sample } from "../samples/travel";

/** 1761 ServiceAlert: a notice about service: what is wrong and since when, the lines it hits as tags, and keys to see detours or dismiss it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceAlert title={sample.alert_title} body={sample.alert_body} lines={sample.alert_lines} since={sample.alert_since} />
      <ServiceAlert title={sample.alert_title} body={sample.alert_body} lines={sample.alert_lines} since={sample.alert_since} variant="danger" />
    </View>
  );
}
