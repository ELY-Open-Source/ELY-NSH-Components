import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0986 MistakeBook: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0986" } });
  await measure(app, "0986 MistakeBook mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0986 MISTAKEBOOK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
