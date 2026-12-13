import { View } from "nsh";
import { CallMinimized } from "ely/social";
import { sample } from "../samples/social";

/** 1937 CallMinimized: a call shrunk to a floating window: the other side's picture or avatar, the time, and mute, expand and end keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <CallMinimized name={sample.people[0]} src="" seconds={61} />
      <CallMinimized name={sample.people[1]} src={sample.avatar} seconds={1342} variant="outline" />
    </View>
  );
}
