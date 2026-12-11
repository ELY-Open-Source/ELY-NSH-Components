import { View } from "nsh";
import { LibraryCatalog } from "ely/gov";
import { sample } from "../samples/gov";

/** 2514 LibraryCatalog: the library catalogue: a field to search it, the matching books with their authors, the chosen book's details, and a reserve key while copies exist. */
export function Demo() {
  return (
    <View class="gap-6">
      <LibraryCatalog titles={sample.books} authors={sample.book_authors} details={sample.book_details} free={[2, 0, 1, 4, 0]} />
      <LibraryCatalog titles={sample.books} authors={sample.book_authors} details={sample.book_details} free={[2, 0, 1, 4, 0]} variant="cells" />
    </View>
  );
}
