import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0087 Image: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0087" } });
  await measure(app, "0087 Image mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0087 IMAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
