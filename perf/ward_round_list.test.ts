import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0864 WardRoundList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0864" } });
  await measure(app, "0864 WardRoundList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0864 WARDROUNDLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
