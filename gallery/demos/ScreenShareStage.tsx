import { View } from "nsh";
import { ScreenShareStage } from "ely/education";
import { sample } from "../samples/education";

/** 0959 ScreenShareStage: what the presenter is sharing: the shared screen live, who is presenting, how many are watching, and keys to ask for control or stop the share. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScreenShareStage src={sample.stream} title={sample.share_title} presenter={sample.class_names[0]} viewers={sample.class_names} />
      <ScreenShareStage src={sample.stream} title={sample.share_title} presenter={sample.class_names[0]} viewers={sample.class_names} live={true} variant="bare" />
    </View>
  );
}
