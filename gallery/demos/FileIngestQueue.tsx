import { View } from "nsh";
import { FileIngestQueue } from "ely/ai";
import { sample } from "../samples/ai";

/** 2583 FileIngestQueue: files going into a knowledge base: a drop area for the file types taken, then each file with its state, progress, speed and time left, to retry or cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <FileIngestQueue files={sample.ingest_files} progress={[1, 0.64, 0.2, 0]} states={[2, 1, 1, 0]} rates={[0, 1048576, 524288, 0]} etas={[0, 8, 31, 0]} />
      <FileIngestQueue files={sample.ingest_files} progress={[1, 1, 0.3, 0]} states={[2, 2, 3, 0]} rates={[0, 0, 0, 0]} etas={[0, 0, 0, 0]} variant="strip" />
    </View>
  );
}
