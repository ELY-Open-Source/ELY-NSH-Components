import { View } from "nsh";
import { ReadyCheck } from "ely/game";

/** 2132 ReadyCheck: a match is found: a ring running out the seconds to answer, how many have accepted as lamps, and keys to accept or decline. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadyCheck left={7} total={10} accepted={6} players={10} />
      <ReadyCheck left={2} total={10} accepted={9} players={10} variant="accent" />
    </View>
  );
}
