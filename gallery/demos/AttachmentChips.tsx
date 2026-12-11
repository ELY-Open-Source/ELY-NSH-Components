import { View } from "nsh";
import { AttachmentChips } from "ely/ai";
import { sample } from "../samples/ai";

/** 2534 AttachmentChips: the files attached to a prompt: a chip for each with its size, how much of the upload limit they fill, and the total. */
export function Demo() {
  return (
    <View class="gap-6">
      <AttachmentChips files={sample.attach_files} sizes={[184320, 2516582, 40960]} limit={20971520} />
      <AttachmentChips files={sample.attach_files} sizes={[184320, 2516582, 40960]} limit={5242880} max={2} variant="rail" />
    </View>
  );
}
