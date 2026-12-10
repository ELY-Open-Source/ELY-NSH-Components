import { View } from "nsh";
import { AudiobookPlayer } from "ely/media";
import { sample } from "../samples/media";

/** 2005 AudiobookPlayer: listening to a book: the cover, title and narrator, the place in the book on a ring, the seek rail, and the transport keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <AudiobookPlayer cover={sample.cover} title={sample.books[0]} narrator={sample.hosts[0]} at={320} length={1860} done={0.42} />
      <AudiobookPlayer cover={sample.cover} title={sample.books[1]} narrator={sample.hosts[1]} at={40} length={1500} done={0.08} variant="strip" />
    </View>
  );
}
