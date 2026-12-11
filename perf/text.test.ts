import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0059 Text: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0059" } });
  await measure(app, "0059 Text mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0059 TEXT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
