import { View } from "nsh";
import { DebugConsole } from "ely/game";
import { sample } from "../samples/game";

/** 2178 DebugConsole: the in-game console: the log so far, a prompt to type commands such as spawn and teleport, and the commands it knows. */
export function Demo() {
  return (
    <View class="gap-6">
      <DebugConsole lines={sample.console_lines} commands={sample.console_commands} connected />
      <DebugConsole lines={sample.console_lines} commands={sample.console_commands} variant="bare" size="small" />
    </View>
  );
}
