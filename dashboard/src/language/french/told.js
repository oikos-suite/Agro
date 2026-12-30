/**
 * What the server itself says, word for word as it is written in `src/`: its features, and why it
 * refuses something. A sentence it makes up as it goes, with a name in it, stays in English.
 */
export const TOLD = {
  'Audio relay': 'Relais audio',
  'Streams audio between devices through this server when they cannot reach each other directly — listen-along and jams across networks.':
    'Fait passer la musique par ce serveur quand deux appareils ne peuvent pas se joindre directement, pour écouter ensemble depuis des réseaux différents.',
  'Every relayed stream passes through the server\'s uplink in full':
    'Chaque écoute relayée passe entièrement par la connexion du serveur',
  'Library uploads & transfers': 'Envois et transferts',
  'Accepts uploaded files for the library or the spool, and serves them back to the account\'s other devices.':
    'Reçoit des fichiers pour la bibliothèque ou pour un autre appareil, et les redonne aux autres appareils du compte.',
  'Disk for the spool and library, and the upload and download traffic':
    'De la place sur le disque, et le trafic des envois et des téléchargements',
  'Privacy proxy': 'Relais de confidentialité',
  'Fetches metadata and lyrics (Internet Archive, LRCLIB, Nyaa) on the clients\' behalf to hide their IP addresses, caching responses for a day.':
    'Cherche les informations et les paroles (Internet Archive, LRCLIB, Nyaa) à la place des appareils pour cacher leur adresse IP, et garde les réponses un jour.',
  'Outbound requests on behalf of every client': 'Des requêtes sortantes pour chaque appareil',
  'Ephemeral share links': 'Liens de partage temporaires',
  'Self-expiring share URLs served at /share/{token}.':
    'Des liens qui expirent d’eux-mêmes, à l’adresse /share/{token}.',
  'Small: one row per link': 'Léger : une ligne par lien',
  'Friends\' now playing': 'Ce qu’écoutent les amis',
  'Pushes each playing session to the friends who may see it, on every heartbeat. Accounts still choose for themselves whether to share.':
    'Montre ce que chacun écoute aux amis qui ont le droit de le voir, en direct. Chacun choisit toujours s’il partage.',
  'One push per friend per heartbeat — the largest share of CPU on a busy server':
    'Un message par ami à chaque battement : le plus gros travail d’un serveur très utilisé',
  'Listen along': 'Écouter ensemble',
  'Follow a friend\'s playback in real time, with a direct or relayed path to their audio.':
    'Suivez en direct ce qu’écoute un ami, par une connexion directe ou relayée.',
  'One push per listener per heartbeat': 'Un message par auditeur à chaque battement',
  'Shared rooms where friends queue and vote on tracks, kept in step by a server-side clock.':
    'Des salons où les amis ajoutent des titres et votent, tous au même instant grâce à l’horloge du serveur.',
  'A clock tick every two seconds for each live room':
    'Un battement d’horloge toutes les deux secondes pour chaque salon ouvert',
  'Acoustic search': 'Recherche par le son',
  'Finds recordings that sound alike from the vectors clients submit.':
    'Trouve les titres qui se ressemblent, à partir des empreintes envoyées par les appareils.',
  'Vector storage, and a similarity scan per search':
    'La place des empreintes, et une comparaison à chaque recherche',
  'The year-in-review built from an account\'s whole listening history.':
    'Le bilan de l’année, fait de tout l’historique d’un compte.',
  'A full pass over the account\'s history per request':
    'Une lecture de tout l’historique du compte à chaque demande',
  'Popular on Agro': 'Populaire sur Agro',
  'A server-wide chart of what is being played, counted with no account attached and nothing shown below the exposure floor.':
    'Le classement de ce qui est écouté sur tout le serveur, sans aucun nom, et sans rien montrer de ce qui est trop peu écouté.',
  'Small: one counter per track per day': 'Léger : un compteur par titre et par jour',
  'Playlists written from several friends\' listening, refreshed when a member opens one and it is due.':
    'Des playlists faites de ce qu’écoutent plusieurs amis, renouvelées quand quelqu’un les ouvre.',
  'One aggregate query per member each time a blend is rewritten, at most daily':
    'Un calcul par membre à chaque renouvellement, au plus une fois par jour',
  'Cloud backups': 'Sauvegardes sur Agro',
  'Keeps each account\'s last three app backups, sealed on the device under a key this server never holds.':
    'Garde les trois dernières sauvegardes de chaque compte, scellées sur l’appareil avec une clé que ce serveur n’a jamais.',
  'Disk: up to three backups of at most 8 MiB per account':
    'Disque : jusqu’à trois sauvegardes de 8 Mio au plus par compte',
  'Daily database copies': 'Copies de la base',
  'Copies this server\'s own database once a day, to go back to if the file is damaged. The copy made before an update does not depend on this switch.':
    'Copie chaque jour la base de données de ce serveur, pour y revenir si le fichier est abîmé. La copie faite avant une mise à jour ne dépend pas de ce réglage.',
  'Disk: the size of the database, for each of the last seven days unless set otherwise':
    'Disque : la taille de la base, pour chacun des sept derniers jours sauf autre réglage',
  'Storage': 'Stockage',

  'Wander TUI Connector': 'Wander, sur ordinateur',
  'Wanda Android Bridge': 'Wanda, sur Android',
  'Subsonic server address sync': 'Adresse du serveur Subsonic',
  'LRCLIB lyrics source': 'Paroles de LRCLIB',
  'Listening now': 'À l’écoute',
  'Registered devices': 'Appareils associés',
  'Transport': 'Transport',
  'GraphQL over HTTP, WebSocket for push': 'GraphQL par HTTP, WebSocket en direct',
  'Session stored': 'Session gardée',
  'Yes': 'Oui',
  'No': 'Non',
  'Set — readable only on your devices': 'Renseigné, lisible seulement sur vos appareils',
  'Not set': 'Non renseigné',
  'Stored encrypted, alongside the address': 'Gardé chiffré, avec l’adresse',
  'Never synced — entered on each device': 'Jamais synchronisé, tapé sur chaque appareil',
  'Online lookup': 'Recherche en ligne',
  'Enabled': 'Activée',
  'Disabled': 'Désactivée',
  'Fetched by': 'Cherchées par',
  'The client, not the server': 'L’appareil, pas le serveur',

  'Those credentials were not accepted': 'Ce nom ou cette phrase secrète n’a pas été accepté',
  'This account is not active yet': 'Ce compte n’est pas encore actif',
  'This account needs a code from its authenticator':
    'Ce compte demande le code de son application d’authentification',
  'That code was not accepted': 'Ce code n’a pas été accepté',
  'That code is not right.': 'Ce code n’est pas le bon.',
  'This account signs in with kolbxyz. Sign in from the Agro dashboard.':
    'Ce compte se connecte avec kolbxyz. Passez par le tableau de bord d’Agro.',
  'Too many attempts. Wait a few minutes and try again.':
    'Trop d’essais. Attendez quelques minutes, puis réessayez.',
  'This server is not accepting new accounts': 'Ce serveur n’accepte pas de nouveaux comptes',
  'New accounts on this server are created with kolbxyz':
    'Sur ce serveur, les nouveaux comptes se créent avec kolbxyz',
  'That username is not available': 'Ce nom d’utilisateur n’est pas disponible',
  'That username is not usable': 'Ce nom d’utilisateur ne peut pas servir',
  'That invite code is not valid': 'Ce code d’invitation n’est pas valable',
  'That setup token is not valid': 'Ce jeton d’installation n’est pas valable',
  'This server already has an account': 'Ce serveur a déjà un compte',
  'No such account': 'Ce compte n’existe pas',
  'A device needs a name': 'Il faut un nom à cet appareil',
  'That name is too long': 'Ce nom est trop long',
  'That host list is too long': 'Cette liste d’adresses est trop longue',
  'An avatar URL must start with http:// or https://':
    'Le lien d’un avatar commence par http:// ou https://',
  'Two-factor authentication is already enabled on this account':
    'La double authentification est déjà activée sur ce compte',
  'The kolbxyz account does not answer, so nothing has changed. Try again.':
    'Le compte kolbxyz ne répond pas : rien n’a changé. Réessayez.',
  'a username and a password are needed': 'Il faut un nom d’utilisateur et un mot de passe',
  'too many sign-in attempts; try again in a few minutes':
    'Trop d’essais. Réessayez dans quelques minutes.',
  'the music server refused that username or password':
    'Le serveur de musique a refusé ce nom ou ce mot de passe',
  'that account does not administer the music server':
    'Ce compte n’administre pas le serveur de musique',
  'nothing in the batch changes anything': 'Aucun de ces changements ne modifie quoi que ce soit',
  'the library is already being checked': 'La bibliothèque est déjà en cours de vérification'
};
