import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2083 BuffIcons: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2083" } });
  await measure(app, "2083 BuffIcons mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2083 BUFFICONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
