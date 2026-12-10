import { View } from "nsh";
import { UploadWizard } from "ely/media";
import { sample } from "../samples/media";

/** 2014 UploadWizard: uploading a video in steps: drop the file, add the details, pick who sees it, then publish, the step track over each step. */
export function Demo() {
  return (
    <View class="gap-6">
      <UploadWizard file={sample.file_name} />
      <UploadWizard file={sample.file_name} step={2} variant="numbered" />
    </View>
  );
}
