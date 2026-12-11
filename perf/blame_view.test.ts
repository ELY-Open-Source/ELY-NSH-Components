import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1162 BlameView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1162" } });
  await measure(app, "1162 BlameView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1162 BLAMEVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
