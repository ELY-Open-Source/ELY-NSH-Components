import { View } from "nsh";
import { SourceMonitor } from "ely/video";
import { sample } from "../samples/video";

/** 1399 SourceMonitor: the source clip before it goes in: the picture with its timecode, a rail with the in and out, and keys to insert or overwrite. */
export function Demo() {
  return (
    <View class="gap-6">
      <SourceMonitor src={sample.clip_src} name={sample.edit_clips[0]} duration={42} points={[4, 16]} />
      <SourceMonitor src={sample.clip_src} name={sample.edit_clips[1]} duration={30} points={[2, 12]} variant="bare" />
    </View>
  );
}
