import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2491 CallTaking: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2491" } });
  await measure(app, "2491 CallTaking theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
