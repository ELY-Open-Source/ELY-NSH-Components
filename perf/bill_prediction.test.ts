import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2377 BillPrediction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2377" } });
  await measure(app, "2377 BillPrediction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2377 BILLPREDICTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
