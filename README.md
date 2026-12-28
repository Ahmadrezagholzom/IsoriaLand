# نحوه اجرای پروژه

ترمینال را داخل پوشه پروژه باز کنید

فقط بار اول دیتابیس را بسازید

```
mysql -u root -p --default-character-set=utf8mb4
```

```
\. sql/setup.sql
\. sql/admin.sql
exit
```

فایل تنظیمات را بسازید

```
copy .env.example .env
```

در فایل env رمز MySQL خود را به جای YOUR_PASSWORD بنویسید و ذخیره کنید

برنامه را اجرا کنید

```
cargo run
```

این آدرس را در مرورگر باز کنید

```
http://127.0.0.1:3000
```
