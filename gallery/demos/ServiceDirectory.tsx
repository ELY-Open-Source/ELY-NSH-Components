import { View } from "nsh";
import { ServiceDirectory } from "ely/gov";
import { sample } from "../samples/gov";

/** 2413 ServiceDirectory: the services guide: topics as tabs with their counts, and the services under the chosen topic with a line each, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ServiceDirectory topics={sample.service_topics} services={sample.services} notes={sample.service_notes} groups={[0, 0, 1, 1, 2, 2]} />
      <ServiceDirectory topics={sample.service_topics} services={sample.services} notes={sample.service_notes} groups={[0, 0, 1, 1, 2, 2]} variant="index" />
    </View>
  );
}
