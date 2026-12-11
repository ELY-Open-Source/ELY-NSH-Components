import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1020 LibraryLoan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1020" } });
  await measure(app, "1020 LibraryLoan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1020 LIBRARYLOAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
