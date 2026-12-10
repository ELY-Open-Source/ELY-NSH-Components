import { View } from "nsh";
import { DataDownload } from "ely/social";

/** 1949 DataDownload: a copy of your data: what to include, the file format, the request key, then the file being prepared and a download key once it is ready. */
export function Demo() {
  return (
    <View class="gap-6">
      <DataDownload state={0} progress={0} />
      <DataDownload state={1} progress={0.35} variant="card" />
    </View>
  );
}
