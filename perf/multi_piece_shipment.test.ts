import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0713 MultiPieceShipment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0713" } });
  await measure(app, "0713 MultiPieceShipment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0713 MULTIPIECESHIPMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
