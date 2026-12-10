import { View } from "nsh";
import { FileMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1850 FileMessage: a file sent in a chat: its plate with name, kind and size, a download bar while it comes in, and the sender's line under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FileMessage name={sample.file_name} kind="PDF" bytes={482000} progress={1} sender={sample.file_sender} />
      <FileMessage name={sample.file_name} kind="PDF" bytes={482000} progress={0.4} sender={sample.file_sender} variant="tile" />
    </View>
  );
}
