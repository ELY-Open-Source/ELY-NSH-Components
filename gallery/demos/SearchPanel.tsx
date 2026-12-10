import { View } from "nsh";
import { SearchPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1259 SearchPanel: searching a workspace: the query, a match case chip, a count of matches and files, and each matching line under its file with the match marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <SearchPanel query="config" files={sample.search_files} owners={sample.search_owners} lines={sample.search_lines} numbers={sample.search_numbers} />
      <SearchPanel query="config" files={sample.search_files} owners={sample.search_owners} lines={sample.search_lines} numbers={sample.search_numbers} variant="underline" />
    </View>
  );
}
