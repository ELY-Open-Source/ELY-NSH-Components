import { View } from "nsh";
import { PunchInOut } from "ely/audio";

/** 1335 PunchInOut: recording over part of a take: off, punch in, or punch in and out, the bars it records with two thumbs, a lamp while armed, and the range as words. */
export function Demo() {
  return (
    <View class="gap-6">
      <PunchInOut start={17} end={20} total={64} />
      <PunchInOut start={33} end={36} total={64} variant="bar" />
    </View>
  );
}
