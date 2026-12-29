/** The settings page, and two-factor sign-in wherever it is asked for. */
export const SETTINGS = {
  'Turn on two-factor sign-in.': 'Activez la double authentification.',
  'A leaked passphrase alone won\'t be enough.': 'Une phrase secrète volée ne suffira plus.',
  'The server could not create its key file. Check that its data folder is writable, or set <code>AGRO_SECRET_KEY</code> yourself.':
    'Le serveur n’a pas pu créer son fichier de clé. Vérifiez qu’il peut écrire dans son dossier de données, ou définissez <code>AGRO_SECRET_KEY</code> vous-même.',
  'This server is not set up for it yet. Ask its administrator.':
    'Ce serveur n’est pas encore prêt pour cela. Demandez à son administrateur.',
  'Set it up': 'Activer',
  'Set up two-factor authentication': 'Activez la double authentification',
  'This server requires administrators to use a second factor. Scan this with an authenticator app, then enter the code it shows.':
    'Ce serveur demande la double authentification à ses administrateurs. Scannez ceci avec une application d’authentification, puis tapez le code qu’elle affiche.',
  'Or enter this secret by hand:': 'Ou tapez ce code secret à la main :',
  'Code from your app': 'Code de votre application',
  'The code is six digits.': 'Le code a six chiffres.',
  'Verify and enable': 'Vérifier et activer',
  'Preparing…': 'Préparation…',
  'Sign out instead': 'Se déconnecter plutôt',
  '<b>If this says the server cannot store secrets,</b> it has no <code>AGRO_SECRET_KEY</code> set. Two-factor secrets are encrypted at rest, and the server refuses to store them in the clear rather than pretending to protect them. Set one in the service environment and restart.':
    '<b>Si le serveur dit qu’il ne peut pas garder de secrets,</b> c’est qu’<code>AGRO_SECRET_KEY</code> n’est pas définie. Ces secrets sont chiffrés sur le disque, et le serveur refuse de les garder en clair plutôt que de faire semblant de les protéger. Définissez-en une dans l’environnement du service, puis redémarrez-le.',
  'Save your recovery codes': 'Notez vos codes de secours',
  'These are shown <b>once</b>. Each works a single time and can be used in place of a code if you lose your authenticator. Without them, a lost phone is a lost account.':
    'Ils ne sont affichés <b>qu’une fois</b>. Chacun sert une seule fois, à la place d’un code, si vous perdez votre application d’authentification. Sans eux, un téléphone perdu est un compte perdu.',
  '{0} other device was signed out.': '{0} autre appareil a été déconnecté.',
  '{0} other devices were signed out.': '{0} autres appareils ont été déconnectés.',
  'Enrolling revokes credentials issued before the second factor existed — sign Wanda and Wander in again to reconnect them.':
    'L’activation annule les connexions faites avant elle : reconnectez Wanda et Wander pour les retrouver.',
  'Copy your recovery codes': 'Copiez vos codes de secours',
  'Copy and continue': 'Copier et continuer',

  'Two-factor sign-in': 'Double authentification',
  'A code from your authenticator app, on top of your passphrase.':
    'Un code de votre application d’authentification, en plus de votre phrase secrète.',
  'Turn on': 'Activer',
  'These are shown <b>once</b>. The server keeps only digests of them and cannot show them again. Each one works a single time, and any of them can be used in place of a code if you lose your authenticator — without them, a lost phone means a lost account.':
    'Ils ne sont affichés <b>qu’une fois</b>. Le serveur n’en garde que des empreintes et ne peut pas les montrer à nouveau. Chacun sert une seule fois, à la place d’un code, si vous perdez votre application d’authentification. Sans eux, un téléphone perdu est un compte perdu.',
  'Copy all': 'Tout copier',
  'I have saved them': 'Je les ai notés',
  'Two-factor authentication is on': 'La double authentification est activée',
  'Two-factor authentication is on.': 'La double authentification est activée.',
  'Two-factor authentication is off.': 'La double authentification est désactivée.',
  'Two-factor authentication is on. {0} other device was signed out — sign it in again to reconnect.':
    'La double authentification est activée. {0} autre appareil a été déconnecté : reconnectez-le.',
  'Two-factor authentication is on. {0} other devices were signed out — sign them in again to reconnect.':
    'La double authentification est activée. {0} autres appareils ont été déconnectés : reconnectez-les.',
  'Turning this off, or issuing new recovery codes, needs a current code — a recovery code works here too. Without that check, a stolen session could simply remove the protection it never had to pass.':
    'Pour la désactiver, ou pour obtenir de nouveaux codes de secours, il faut un code du moment. Un code de secours marche aussi. Sans cela, une session volée pourrait simplement retirer une protection qu’elle n’a jamais eu à passer.',
  'Current code': 'Code du moment',
  'New recovery codes': 'Nouveaux codes de secours',
  'New recovery codes issued. The previous set no longer works.':
    'Voici de nouveaux codes de secours. Les précédents ne marchent plus.',
  'Turn off 2FA': 'Désactiver',
  'Turn off two-factor sign-in?': 'Désactiver la double authentification ?',
  'Turn it off': 'Désactiver',
  'Your passphrase alone will be enough to sign in.':
    'Votre phrase secrète suffira pour se connecter.',
  'Enter a current code (or a recovery code) to turn this off.':
    'Tapez un code du moment (ou un code de secours) pour la désactiver.',
  'Enter a current code to issue a new set.':
    'Tapez un code du moment pour obtenir de nouveaux codes.',
  'Scan the QR code with your authenticator app (Google Authenticator, Aegis, 1Password):':
    'Scannez le QR code avec votre application d’authentification (Google Authenticator, Aegis, 1Password) :',
  'Manual entry secret:': 'Code secret à taper à la main :',
  '6-digit code': 'Code à 6 chiffres',
  'Verify & Enable': 'Vérifier et activer',
  'Add an extra layer of security requiring a 6-digit one-time code when signing in.':
    'Ajoutez une protection : un code à 6 chiffres, valable une seule fois, à chaque connexion.',

  'Your kolbxyz account': 'Votre compte kolbxyz',
  'Your name, your animal and how you sign in are the same everywhere.':
    'Votre nom, votre animal, votre langue et votre façon de vous connecter sont les mêmes partout.',
  'Your old passphrase no longer signs you in, but it still opens your encrypted backups: keep it.':
    'Votre ancienne phrase secrète ne vous connecte plus, mais elle ouvre toujours vos sauvegardes chiffrées : gardez-la.',
  'Open my account': 'Ouvrir mon compte',
  'Your name': 'Votre nom',
  'Avatar link': 'Lien de l’avatar',
  'Bio': 'Bio',
  'A short note about your music taste': 'Quelques mots sur vos goûts musicaux',
  'Friends see what you play.': 'Vos amis voient ce que vous écoutez.',
  'Circle stats': 'Statistiques du cercle',
  'You count in recaps.': 'Vous comptez dans les bilans.',
  'Milestones': 'Étapes',
  'Friends see your streaks.': 'Vos amis voient vos séries.',
  'Findable': 'Trouvable',
  'You appear in search.': 'On vous trouve par la recherche.',
  'Everyone chart': 'Classement général',
  'Your plays count, unnamed.': 'Vos écoutes comptent, sans votre nom.',

  'Synced to your apps': 'Synchronisé avec vos applications',
  'Set once here, picked up by Wanda and Wander.':
    'À régler une fois ici, Wanda et Wander suivent.',
  'Music server, username and lyrics endpoint are sealed and set.':
    'Le serveur de musique, le nom d’utilisateur et l’adresse des paroles sont scellés et renseignés.',
  'Music server, username and lyrics endpoint are sealed.':
    'Le serveur de musique, le nom d’utilisateur et l’adresse des paroles sont scellés.',
  'This server can’t read them; change them in Wanda or Wander.':
    'Ce serveur ne peut pas les lire : changez-les dans Wanda ou Wander.',
  'Streaming Audio Quality': 'Qualité audio en streaming',
  'FLAC (Lossless Master)': 'FLAC (sans perte)',
  'Opus (High Efficiency)': 'Opus (économe)',
  'MP3 320k (Universal)': 'MP3 320k (universel)',
  'Share Link Domain': 'Domaine des liens de partage',
  'Share Forwarding Allowlist': 'Adresses autorisées pour les partages',
  'The only hosts <code>/listen</code> will forward to. Without an entry here that route would be an open redirect wearing your own domain.':
    'Les seules adresses vers lesquelles <code>/listen</code> renverra. Sans cette liste, n’importe qui pourrait se servir de votre domaine pour rediriger ailleurs.',
  'Rewrite share links onto your own domain': 'Réécrire les liens de partage avec votre domaine',
  'Fetch synced lyrics online': 'Chercher en ligne les paroles synchronisées',

  'Your history': 'Votre historique',
  'Delete listening history from this server.': 'Supprimez vos écoutes de ce serveur.',
  'Which history to delete': 'Quel historique supprimer',
  'All-Time History': 'Tout l’historique',
  'Year {0}': 'Année {0}',
  'Delete history': 'Supprimer l’historique',
  'Delete listening history?': 'Supprimer l’historique d’écoute ?',
  'All of {0} is deleted for good.': 'Toute l’année {0} est supprimée définitivement.',
  'Your whole history, every year of it, is deleted for good.':
    'Tout votre historique, toutes années comprises, est supprimé définitivement.',
  'Delete it': 'Supprimer',
  '{0} play deleted.': '{0} écoute supprimée.',
  '{0} plays deleted.': '{0} écoutes supprimées.'
};
