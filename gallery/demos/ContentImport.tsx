import { View } from "nsh";
import { ContentImport } from "ely/education";
import { sample } from "../samples/education";

/** 1006 ContentImport: bringing in course material from elsewhere: where it comes from, a drop area for packages, each file's upload progress, any problems found in it, and a key that imports it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContentImport files={sample.import_files} progress={[1, 0.45, 0.2]} states={[1, 0, 2]} problems={sample.import_problems} />
      <ContentImport files={sample.import_files.slice(0, 1)} progress={[1]} states={[1]} problems={[]} variant="strip" />
    </View>
  );
}
