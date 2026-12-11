import { View } from "nsh";
import { DocumentUploadGov } from "ely/gov";
import { sample } from "../samples/gov";

/** 2416 DocumentUploadGov: the documents a case needs: each needed paper marked received or missing with a bar for how many are in, a drop area for scans, and the files sent so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <DocumentUploadGov needed={sample.needed_documents} received={[0, 2]} files={sample.sent_files} sizes={[182000, 940000]} />
      <DocumentUploadGov needed={sample.needed_documents} received={[0, 2]} files={sample.sent_files} sizes={[182000, 940000]} variant="strip" />
    </View>
  );
}
