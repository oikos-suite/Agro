import { ArrowUpRight, Check, Save } from 'lucide-react';
import Avatar from '../../Avatar.jsx';
import { usePerson } from '../../friends/people.js';
import PrivacyTiles from './PrivacyTiles.jsx';

/**
 * How friends see you, beside who may see what. Saved together, as one form. With a kolbxyz account
 * the name and the animal are that account's: they are shown here and changed there.
 */
export default function ProfileSection({
  username,
  profile,
  onProfileChange,
  visibility,
  onVisibilityChange,
  onSave,
  saved
}) {
  const { name, account } = usePerson(username);
  const field = (key) => ({
    className: 'form-input',
    value: profile[key],
    onChange: (e) => onProfileChange({ ...profile, [key]: e.target.value })
  });

  return (
    <form onSubmit={onSave} className="card profile-card">
      <div className="profile-row">
        <div className="profile-preview">
          <Avatar username={username} size={88} />
          <span className="profile-preview-name">{account ? name : profile.displayName || username}</span>
          {(profile.bio || !account) && <span className="profile-preview-bio">{profile.bio || `@${username}`}</span>}
        </div>

        <div className="profile-fields">
          {account ? (
            <div className="field-wide profile-account">
              <span className="profile-account-text">
                <b>Your kolbxyz account</b>
                <span>Your name, your animal and how you sign in are the same everywhere.</span>
              </span>
              <a className="btn btn-secondary" href={`${account}/#you`} target="_blank" rel="noopener noreferrer">
                Open my account <ArrowUpRight size={17} />
              </a>
            </div>
          ) : (
            <>
              <label className="field">
                <span className="form-label">Name</span>
                <input type="text" placeholder="Your name" {...field('displayName')} />
              </label>
              <label className="field">
                <span className="form-label">Avatar link</span>
                <input type="url" placeholder="https://example.com/avatar.png" {...field('avatarUrl')} />
              </label>
            </>
          )}
          <label className="field field-wide">
            <span className="form-label">Bio</span>
            <textarea rows={2} placeholder="A short note about your music taste" {...field('bio')} />
          </label>
        </div>
      </div>

      <PrivacyTiles visibility={visibility} onChange={onVisibilityChange} />

      <div className="form-actions">
        <button type="submit" className="btn btn-primary">
          {saved ? <Check size={14} /> : <Save size={14} />}
          <span>{saved ? 'Saved' : 'Save'}</span>
        </button>
      </div>
    </form>
  );
}
