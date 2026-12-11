import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0728 PickPathMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0728" } });
  await measure(app, "0728 PickPathMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0728 PICKPATHMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
