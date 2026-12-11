import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1170 MergeBox: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1170" } });
  await measure(app, "1170 MergeBox mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1170 MERGEBOX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
