import { View } from "nsh";
import { WorkshopUpload } from "ely/game";
import { sample } from "../samples/game";

/** 2184 WorkshopUpload: sharing a creation: its title, what it is, tags, who can see it, the files to upload with their sizes, and an upload key held back until it has a title and files. */
export function Demo() {
  return (
    <View class="gap-6">
      <WorkshopUpload files={sample.upload_files} sizes={[48000000, 1200000]} />
      <WorkshopUpload variant="bare" />
    </View>
  );
}
