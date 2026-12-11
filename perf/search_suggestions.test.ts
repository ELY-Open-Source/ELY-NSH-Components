import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0609 SearchSuggestions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0609" } });
  await measure(app, "0609 SearchSuggestions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0609 SEARCHSUGGESTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
