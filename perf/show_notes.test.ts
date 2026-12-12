import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1997 ShowNotes: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1997" } });
  await measure(app, "1997 ShowNotes theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
