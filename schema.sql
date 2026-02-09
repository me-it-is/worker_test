DROP TABLE IF EXISTS Students;
DROP TABLE IF EXISTS Attendance;
DROP TABLE IF EXISTS SessionKeys;
CREATE TABLE IF NOT EXISTS Students (SchoolId INTEGER PRIMARY KEY, Name TEXT);
CREATE TABLE IF NOT EXISTS Attendance (SchoolId INTEGER, TimeCheckedIn DATETIME, TimeCheckedOut DATETIME);
CREATE TABLE IF NOT EXISTS SessionKeys (SessionId INTEGER PRIMARY KEY, AccessLevel TEXT, TimeCreated DATETIME, ExpiryTime DATETIME);
INSERT INTO Students (SchoolId, Name) VALUES (3378240304156, 'Dijon Mustard');
INSERT INTO Attendance (SchoolId, TimeCheckedIn, TimeCheckedOut) VALUES (3378240304156, unixepoch('1970-01-01'), unixepoch('1970-01-02'));
INSERT INTO SessionKeys (SessionId, AccessLevel, TimeCreated, ExpiryTime) VALUES (8248, 'Admin', unixepoch('1970-01-01'), unixepoch('2027-01-01'))