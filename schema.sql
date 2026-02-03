DROP TABLE IF EXISTS Attendance;
DROP TABLE IF EXISTS SessionKeys;
CREATE TABLE IF NOT EXISTS Attendance (SchoolId INTEGER , Name TEXT, TimeCheckedIn DATETIME, TimeCheckedOut DATETIME);
CREATE TABLE IF NOT EXISTS SessionKeys (SessionId INTEGER PRIMARY KEY, AccessLevel TEXT, TimeCreated DATETIME, ExpiryTime DATETIME);
INSERT INTO Attendance (SchoolId, Name, TimeCheckedIn, TimeCheckedOut) VALUES (3378240304156, 'Dijon Mustard', unixepoch('1970-01-01'), unixepoch('1970-01-02'));
INSERT INTO SessionKeys (SessionId, AccessLevel, TimeCreated, ExpiryTime) VALUES (8248, 'Admin', unixepoch('1970-01-01'), unixepoch('2027-01-01'))