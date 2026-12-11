import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0822 LabResultCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0822" } });
  await measure(app, "0822 LabResultCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0822 LABRESULTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
