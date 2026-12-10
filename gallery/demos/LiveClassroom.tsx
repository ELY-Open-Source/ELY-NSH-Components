import { View } from "nsh";
import { LiveClassroom } from "ely/education";
import { sample } from "../samples/education";

/** 0950 LiveClassroom: a class in session: the teacher and students as video tiles, who is here on a roster, a key to raise a hand, and the call keys to mute, share or leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveClassroom title={sample.class_title} names={sample.class_names} sources={sample.class_sources} statuses={sample.class_statuses} speaker={0} />
      <LiveClassroom title={sample.class_title} names={sample.class_names} sources={sample.class_sources} statuses={sample.class_statuses} speaker={2} variant="grid" />
    </View>
  );
}
