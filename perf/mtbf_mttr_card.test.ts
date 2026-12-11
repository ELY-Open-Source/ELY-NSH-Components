import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2219 MtbfMttrCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2219" } });
  await measure(app, "2219 MtbfMttrCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2219 MTBFMTTRCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
