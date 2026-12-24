/** Counts the purchases recorded from the menu, so that the page behind can load them */
class RecordedPurchases {
  count = $state(0);

  announce() {
    this.count += 1;
  }
}

export const recordedPurchases = new RecordedPurchases();
