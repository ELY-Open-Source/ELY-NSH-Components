import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0882 WindowLevelControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0882" } });
  await measure(app, "0882 WindowLevelControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0882 WINDOWLEVELCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
