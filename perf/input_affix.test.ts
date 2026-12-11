import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0023 InputAffix: types between the affixes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0023" } });
  await app.press("0023 INPUTAFFIX");
  await measure(app, "0023 InputAffix type", async () => {
    for (let i = 0; i < 4; i++) {
      await app.type("label:CARRIER FREQUENCY >> nth=0", "120.50");
      await app.type("label:LIMIT PRICE >> nth=0", "42.10");
      await app.clear("label:CARRIER FREQUENCY >> nth=0");
      await app.clear("label:LIMIT PRICE >> nth=0");
    }
  });
}, 60_000);
