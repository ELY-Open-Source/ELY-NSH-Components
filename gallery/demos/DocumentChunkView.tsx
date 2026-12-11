import { View } from "nsh";
import { DocumentChunkView } from "ely/ai";
import { sample } from "../samples/ai";

/** 2570 DocumentChunkView: a document as the chunks it was split into: the document and its chunk count, keys to page through the chunks, the chunk with a search term marked, and its tokens. */
export function Demo() {
  return (
    <View class="gap-6">
      <DocumentChunkView document="Handbook.pdf" chunks={sample.doc_chunks} tokens={[412, 388, 401, 120]} query={sample.doc_query} />
      <DocumentChunkView document="Handbook.pdf" chunks={sample.doc_chunks} tokens={[412, 388, 401, 120]} query={sample.doc_query} variant="underline" />
    </View>
  );
}
