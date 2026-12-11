import { View } from "nsh";
import { TerminalTrace } from "ely/ai";
import { sample } from "../samples/ai";

/** 2557 TerminalTrace: the commands an agent ran: the console with each command and its output, live while the session runs, and the last exit code and time. */
export function Demo() {
  return (
    <View class="gap-6">
      <TerminalTrace lines={sample.term_lines} running exit="0" duration="3.1 s" />
      <TerminalTrace lines={sample.term_lines_2} exit="1" duration="0.4 s" variant="bare" />
    </View>
  );
}
