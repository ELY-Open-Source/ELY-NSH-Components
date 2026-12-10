import { View } from "nsh";
import { OpenApiDocs } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1220 OpenApiDocs: reference docs for an API: the endpoints grouped by tag in a side bar, and the chosen endpoint's method and path, summary and an example response. */
export function Demo() {
  return (
    <View class="gap-6">
      <OpenApiDocs tags={sample.api_tags} endpoints={sample.endpoints} members={sample.endpoint_tags} summaries={sample.endpoint_summaries} examples={sample.endpoint_examples} />
      <OpenApiDocs tags={sample.api_tags} endpoints={sample.endpoints} members={sample.endpoint_tags} summaries={sample.endpoint_summaries} examples={sample.endpoint_examples} variant="ink" />
    </View>
  );
}
