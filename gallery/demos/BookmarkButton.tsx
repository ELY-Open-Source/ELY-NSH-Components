import { View } from "nsh";
import { BookmarkButton } from "ely/social";
import { sample } from "../samples/social";

/** 1880 BookmarkButton: a save key that fills while saved and a folder key opening the collections; saving drops a notice with an undo key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BookmarkButton saved={false} collections={sample.collections} />
      <BookmarkButton saved={true} collections={sample.collections} variant="accent" />
    </View>
  );
}
