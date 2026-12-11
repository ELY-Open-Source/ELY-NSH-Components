import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2238 AndonBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2238" } });
  await measure(app, "2238 AndonBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2238 ANDONBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
