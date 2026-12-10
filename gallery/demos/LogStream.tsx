import { View } from "nsh";
import { LogStream } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1200 LogStream: logs as they arrive: a live lamp, a switch between services, a count of lines, and the stream filtered by level and pinned to the newest line. */
export function Demo() {
  return (
    <View class="gap-6">
      <LogStream services={sample.services} sources={sample.log_sources} lines={sample.log_lines} live={true} />
      <LogStream services={sample.services} sources={sample.log_sources} lines={sample.log_lines} live={false} variant="bare" />
    </View>
  );
}
