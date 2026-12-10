import { View } from "nsh";
import { PathologySlideViewer } from "ely/medical";
import { sample } from "../samples/medical";

/** 0886 PathologySlideViewer: a pathology slide under two stains: a divider wiped across to compare the stains, the magnification picked from five to forty times, and the case and stain named. */
export function Demo() {
  return (
    <View class="gap-6">
      <PathologySlideViewer case={sample.path_case} before={sample.photos[1]} after={sample.photos[2]} />
      <PathologySlideViewer case={sample.path_case} before={sample.photos[1]} after={sample.photos[2]} variant="fade" />
    </View>
  );
}
