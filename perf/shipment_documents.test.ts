import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0714 ShipmentDocuments: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0714" } });
  await measure(app, "0714 ShipmentDocuments theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
