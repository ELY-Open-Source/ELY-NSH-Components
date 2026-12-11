import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1160 FileTree: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1160" } });
  await measure(app, "1160 FileTree mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1160 FILETREE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
