import { View } from "nsh";
import { CodeViewer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1161 CodeViewer: one file read-only: its path and line count over the code with marked lines on the rail, a copy key, and a status strip with the language, the lines and the marks. */
export function Demo() {
  return (
    <View class="gap-6">
      <CodeViewer path={sample.code_path} code={sample.code} language={sample.code_language} marked={sample.code_marked} />
      <CodeViewer path={sample.code_path} code={sample.code} language={sample.code_language} marked={sample.code_marked} variant="bare" />
    </View>
  );
}
