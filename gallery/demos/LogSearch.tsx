import { View } from "nsh";
import { LogSearch } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1199 LogSearch: searching logs: a search bar scoped to all services or one, the matches counted by level, and the matching lines with time, service, level and message. */
export function Demo() {
  return (
    <View class="gap-6">
      <LogSearch services={sample.services} sources={sample.log_sources} times={sample.log_times} levels={sample.log_levels} messages={sample.log_messages} />
      <LogSearch services={sample.services} sources={sample.log_sources} times={sample.log_times} levels={sample.log_levels} messages={sample.log_messages} variant="inset" />
    </View>
  );
}
