import { View } from "nsh";
import { StreamKeyField } from "ely/video";

/** 1490 StreamKeyField: the stream key: hidden until shown, a key to copy it, and a key to make a new one after a check. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreamKeyField value="live_8f2k-91x0-a7qe" />
      <StreamKeyField value="live_3jd0-77ab-c1mz" variant="plain" />
    </View>
  );
}
