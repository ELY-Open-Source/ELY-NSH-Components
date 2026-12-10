import { View } from "nsh";
import { RelinkMedia } from "ely/video";
import { sample } from "../samples/video";

/** 1439 RelinkMedia: clips whose files went missing: each missing file to jump to, a folder to search, and a key to relink them all. */
export function Demo() {
  return (
    <View class="gap-6">
      <RelinkMedia missing={sample.missing_files} folder="/Volumes/Raid/Harbour" />
      <RelinkMedia missing={sample.missing_files} folder="" variant="banner" />
    </View>
  );
}
