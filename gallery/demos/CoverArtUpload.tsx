import { View } from "nsh";
import { CoverArtUpload } from "ely/audio";
import { sample } from "../samples/audio";

/** 1384 CoverArtUpload: a release's cover art: the picture frame to upload or replace it, the upload progress, and the size and format stores ask for. */
export function Demo() {
  return (
    <View class="gap-6">
      <CoverArtUpload src={sample.cover} specs={sample.cover_specs} />
      <CoverArtUpload src="" progress={0.4} specs={sample.cover_specs} variant="wide" />
    </View>
  );
}
