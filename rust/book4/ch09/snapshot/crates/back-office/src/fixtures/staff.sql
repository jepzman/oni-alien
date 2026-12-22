-- Test staff, all with the password "correct horse battery" (the Argon2id hash was made by auth::hash_password).
INSERT INTO staff (username, password_hash, role) VALUES
    ('olive', '$argon2id$v=19$m=19456,t=2,p=1$z59Re2+zliNGyYSrML+znw$1wlj9/8IM+oDXAOL5QaoSioBKTNGlll19tIvM2/8VTc', 'owner'),
    ('ana',   '$argon2id$v=19$m=19456,t=2,p=1$z59Re2+zliNGyYSrML+znw$1wlj9/8IM+oDXAOL5QaoSioBKTNGlll19tIvM2/8VTc', 'manager'),
    ('ben',   '$argon2id$v=19$m=19456,t=2,p=1$z59Re2+zliNGyYSrML+znw$1wlj9/8IM+oDXAOL5QaoSioBKTNGlll19tIvM2/8VTc', 'cashier');
