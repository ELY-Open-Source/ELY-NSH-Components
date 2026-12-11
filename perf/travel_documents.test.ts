import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1828 TravelDocuments: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1828" } });
  await measure(app, "1828 TravelDocuments mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1828 TRAVELDOCUMENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
