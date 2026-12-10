import { View } from "nsh";
import { SpanDetail } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1202 SpanDetail: one span: its name with an ok or error badge and a key to copy its ID, its service, operation, start and duration, and its attributes as a JSON tree. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpanDetail name={sample.span_name} id={sample.span_id} facts={sample.span_facts} attributes={sample.span_attributes} />
      <SpanDetail name={sample.span_name} id={sample.span_id} status={1} facts={sample.span_facts} attributes={sample.span_attributes} variant="text" />
    </View>
  );
}
