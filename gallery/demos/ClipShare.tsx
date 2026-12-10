import { View } from "nsh";
import { ClipShare } from "ely/media";
import { sample } from "../samples/media";

/** 2004 ClipShare: sharing a moment: the waveform where a drag marks the clip, the clip's start and length, and a share key opening where to send it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipShare peaks={sample.wave} length={2880} link={sample.clip_link} />
      <ClipShare peaks={sample.wave} length={2880} link={sample.clip_link} variant="ink" />
    </View>
  );
}
