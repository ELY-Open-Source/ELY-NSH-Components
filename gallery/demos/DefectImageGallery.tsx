import { View } from "nsh";
import { DefectImageGallery } from "ely/industry";
import { sample } from "../samples/industry";

/** 2252 DefectImageGallery: photos of defects: chips to filter by defect kind, and the photos with captions to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <DefectImageGallery images={sample.defect_images} captions={sample.defect_captions} kinds={sample.defects} />
      <DefectImageGallery images={sample.defect_images} captions={sample.defect_captions} kinds={sample.defects} variant="strip" />
    </View>
  );
}
