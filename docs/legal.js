// The footer's legal notices, shown in a dialog this script adds to the page.

const legalDialog = document.createElement('dialog');
legalDialog.className = 'modal modal-legal';
legalDialog.setAttribute('aria-labelledby', 'legal-title');
legalDialog.innerHTML = `
    <button class="modal-close" aria-label="Close dialog"><svg class="icon" aria-hidden="true"><use href="./icons.svg#x" /></svg></button>
    <h3 id="legal-title"></h3>
    <div class="legal-body"></div>`;
document.body.append(legalDialog);
const legalTitle = legalDialog.querySelector('h3');
const legalContent = legalDialog.querySelector('.legal-body');
legalDialog.querySelector('.modal-close').addEventListener('click', () => legalDialog.close());

const LEGAL_DOCS = {
  takedown: {
    title: "Notice & Takedown Procedure (DMCA / LCEN / EU DSA)",
    body: `<p>Agro enforces an expedited Notice and Takedown procedure. If you are a copyright holder or authorized representative and believe content routed through an Agro instance infringes your rights, please submit a written notification to <strong>abuse@kolbxyz.xyz</strong>.</p>
           <p>Your notification must include: (1) identification of the copyrighted work, (2) the exact URL or session hash, (3) contact information, and (4) a statement of good faith belief.</p>
           <p>Confirmed infringing identifiers and access keys will be promptly revoked from relay servers.</p>`
  },
  intermediary: {
    title: "Host Immunity & Passive Conduit Status",
    body: `<p>Agro operates as a strictly passive, neutral technical conduit and hosting provider (Directive 2000/31/EC, EU DSA Regulation, and 17 U.S.C. § 512).</p>
           <p>The system leverages client-side zero-knowledge encryption and automated peer routing. The server infrastructure does not curate, select, modify, or index user streams.</p>`
  },
  liability: {
    title: "User Responsibility & Indemnity",
    body: `<p>Instance operators and end users retain sole civil and criminal liability for all sound recordings and media synced through their devices.</p>
           <p>Users must ensure they possess the necessary rights or statutory licenses before syncing or streaming audio. Agro disclaims any liability arising from unlawful user broadcasts.</p>`
  }
};

function openLegal(key) {
  const doc = LEGAL_DOCS[key];
  if (!doc) return;
  legalTitle.textContent = doc.title;
  legalContent.innerHTML = doc.body;
  legalDialog.showModal();
}
