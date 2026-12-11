import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0769 TenderBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0769" } });
  await measure(app, "0769 TenderBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0769 TENDERBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
